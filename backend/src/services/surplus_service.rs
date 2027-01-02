//! Surplus domain service.
//!
//! A cooperative surplus is a period total shared among the members of a unit.
//! The share of each member follows a criterion: the transaction volume they
//! moved in the period, or the capital share they hold. The first piece of this
//! service is the proportional allocation itself: splitting an exact total
//! across weighted members without losing or inventing a single cent.

use std::collections::HashMap;

use diesel::{ExpressionMethods, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use time::{Date, Duration, Month, OffsetDateTime, UtcOffset};
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{
    capital_shares, financial_entries, members, surplus_distributions, surpluses,
};
use crate::errors::{AppError, AppResult};
use crate::models::capital_share::CapitalSharePaymentStatus;
use crate::models::financial_entry::FinancialEntryType;
use crate::models::member::MemberStatus;
use crate::models::surplus::{DistributionCriteria, Surplus, SurplusStatus};
use crate::models::surplus_distribution::NewSurplusDistribution;
use crate::services::mutual_credit_service::post_normal_on_conn;

/// Splits `total_cents` across members proportionally to their `weights`
/// (a `member_id` and a non-negative weight each), using the largest remainder
/// method so the shares sum exactly to the total. Every member of `weights`
/// gets a row, even one with a zero weight. Ties in the leftover cents go to
/// the members that appear first.
pub fn allocate_proportional(
    total_cents: i64,
    weights: &[(Uuid, i64)],
) -> AppResult<Vec<(Uuid, i64)>> {
    if total_cents < 0 {
        return Err(AppError::Validation(
            "the surplus total cannot be negative".to_string(),
        ));
    }
    if weights.iter().any(|(_, weight)| *weight < 0) {
        return Err(AppError::Validation(
            "the surplus weight cannot be negative".to_string(),
        ));
    }

    let total = total_cents as i128;
    let sum_weights: i128 = weights.iter().map(|(_, weight)| *weight as i128).sum();

    // Without weight there is no basis for the split: a zero total is simply
    // shared as nothing, but a positive one cannot be handed out.
    if sum_weights == 0 {
        if total > 0 {
            return Err(AppError::Validation(
                "a positive surplus cannot be shared with no weight".to_string(),
            ));
        }
        return Ok(weights.iter().map(|(id, _)| (*id, 0)).collect());
    }

    // Exact integer division: every floor share and its fractional remainder.
    // i128 keeps the total x weight product out of i64 overflow.
    let mut members: Vec<(Uuid, i128, i128)> = Vec::with_capacity(weights.len());
    let mut floor_sum = 0i128;
    for (id, weight) in weights {
        let numerator = total * (*weight as i128);
        let floor = numerator / sum_weights;
        floor_sum += floor;
        members.push((*id, floor, numerator % sum_weights));
    }

    // Hand the leftover cents to the largest remainders; ties keep input order.
    let leftover = (total - floor_sum) as usize;
    let mut order: Vec<usize> = (0..members.len()).collect();
    order.sort_by(|&left, &right| {
        members[right]
            .2
            .cmp(&members[left].2)
            .then(left.cmp(&right))
    });
    let mut amounts: Vec<i128> = members.iter().map(|(_, floor, _)| *floor).collect();
    for index in order.iter().take(leftover) {
        amounts[*index] += 1;
    }

    Ok(members
        .into_iter()
        .zip(amounts)
        .map(|((id, _, _), amount)| (id, amount as i64))
        .collect())
}

/// The UTC midnight bounds of the calendar month containing `now`: the first
/// instant of that month and the first instant of the following one.
fn current_period_bounds(now: OffsetDateTime) -> AppResult<(OffsetDateTime, OffsetDateTime)> {
    let period_start = Date::from_calendar_date(now.year(), now.month(), 1)
        .map_err(|_| AppError::Internal("invalid period start".to_string()))?
        .midnight()
        .assume_offset(UtcOffset::UTC);
    let next_month = now.month().next();
    let next_year = if next_month == Month::January {
        now.year() + 1
    } else {
        now.year()
    };
    let period_end = Date::from_calendar_date(next_year, next_month, 1)
        .map_err(|_| AppError::Internal("invalid period end".to_string()))?
        .midnight()
        .assume_offset(UtcOffset::UTC);
    Ok((period_start, period_end))
}

/// Loads the member list of a unit and its purchase-debit rows inside a
/// period. `active_only` restricts the member list: the distribution
/// criterion weighs active members, while the simulator counts every member
/// status because past purchases moved the unit volume.
async fn load_purchase_debit_scope(
    conn: &mut diesel_async::AsyncPgConnection,
    unit_id: Uuid,
    start: OffsetDateTime,
    end: OffsetDateTime,
    active_only: bool,
) -> diesel::result::QueryResult<(Vec<Uuid>, Vec<(Uuid, i64)>)> {
    let mut member_query = members::table.into_boxed();
    if active_only {
        member_query = member_query.filter(members::status.eq(MemberStatus::Active));
    }
    let member_ids: Vec<Uuid> = member_query
        .filter(members::unit_id.eq(unit_id))
        .select(members::id)
        .load::<Uuid>(conn)
        .await?;

    let rows: Vec<(Uuid, i64)> = if member_ids.is_empty() {
        Vec::new()
    } else {
        financial_entries::table
            .filter(financial_entries::member_id.eq_any(&member_ids))
            .filter(financial_entries::entry_type.eq(FinancialEntryType::PurchaseDebit))
            .filter(financial_entries::created_at.ge(start))
            .filter(financial_entries::created_at.lt(end))
            .select((
                financial_entries::member_id,
                financial_entries::amount_cents,
            ))
            .load(conn)
            .await?
    };

    Ok((member_ids, rows))
}

/// One member's share of a surplus, in cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberShare {
    pub member_id: Uuid,
    pub amount_cents: i64,
}

/// Purchase-volume snapshot of a period for the surplus simulator: the
/// member's purchase debits and the whole unit's, bounded by the period's
/// UTC midnight edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PeriodVolume {
    pub period_start: OffsetDateTime,
    pub period_end: OffsetDateTime,
    pub member_volume_cents: i64,
    pub unit_total_volume_cents: i64,
}

pub struct SurplusService {
    db: DBPool,
}

impl SurplusService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    /// Computes each eligible member's share of a surplus under its criterion.
    ///
    /// Only active members of the surplus unit share. TransactionVolume weighs
    /// a member by the purchase debit they moved inside the period;
    /// CapitalShare weighs them by the capital share they have paid. The exact
    /// total is then split by `allocate_proportional`.
    pub async fn calculate_distribution(&self, surplus: &Surplus) -> AppResult<Vec<MemberShare>> {
        let unit_id = surplus.unit_id;
        let criterion = surplus.distribution_criteria;
        let period_start = surplus.period_start;
        let period_end = surplus.period_end;
        let total_cents = surplus.total_amount_cents;

        let weights: Vec<(Uuid, i64)> = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    let (member_ids, rows): (Vec<Uuid>, Vec<(Uuid, i64)>) = match criterion {
                        DistributionCriteria::TransactionVolume => {
                            let start = period_start.midnight().assume_offset(UtcOffset::UTC);
                            let end = period_end
                                .midnight()
                                .assume_offset(UtcOffset::UTC)
                                .saturating_add(Duration::days(1));
                            load_purchase_debit_scope(conn, unit_id, start, end, true).await?
                        },
                        DistributionCriteria::CapitalShare => {
                            let member_ids: Vec<Uuid> = members::table
                                .filter(members::unit_id.eq(unit_id))
                                .filter(members::status.eq(MemberStatus::Active))
                                .select(members::id)
                                .load::<Uuid>(conn)
                                .await?;
                            if member_ids.is_empty() {
                                return Ok(Vec::new());
                            }
                            let rows: Vec<(Uuid, i64)> = capital_shares::table
                                .filter(capital_shares::member_id.eq_any(&member_ids))
                                .filter(
                                    capital_shares::payment_status
                                        .eq(CapitalSharePaymentStatus::Paid),
                                )
                                .select((capital_shares::member_id, capital_shares::amount_cents))
                                .load::<(Uuid, i64)>(conn)
                                .await?;
                            (member_ids, rows)
                        },
                    };

                    let mut totals: HashMap<Uuid, i64> = HashMap::new();
                    for (member_id, amount_cents) in &rows {
                        *totals.entry(*member_id).or_insert(0) += *amount_cents;
                    }
                    Ok(member_ids
                        .iter()
                        .map(|id| (*id, totals.get(id).copied().unwrap_or(0)))
                        .collect())
                })
            })
            .await
            .map_err(AppError::Database)?;

        let allocation = allocate_proportional(total_cents, &weights)?;
        Ok(allocation
            .into_iter()
            .map(|(member_id, amount_cents)| MemberShare {
                member_id,
                amount_cents,
            })
            .collect())
    }

    /// Purchase-volume snapshot of the current calendar month for the member
    /// surplus simulator: the member's purchase debits and the whole unit's
    /// (every member status, since past purchases moved the unit volume),
    /// summed exactly like the TransactionVolume criterion does.
    pub async fn estimate_current_period_volume(
        &self,
        member_id: Uuid,
        unit_id: Uuid,
    ) -> AppResult<PeriodVolume> {
        let now = OffsetDateTime::now_utc();
        let (period_start, period_end) = current_period_bounds(now)?;

        let rows: Vec<(Uuid, i64)> = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    let (_, debit_rows) =
                        load_purchase_debit_scope(conn, unit_id, period_start, period_end, false)
                            .await?;
                    Ok(debit_rows)
                })
            })
            .await
            .map_err(AppError::Database)?;

        let member_volume_cents: i64 = rows
            .iter()
            .filter(|(entry_member_id, _)| *entry_member_id == member_id)
            .map(|(_, amount_cents)| *amount_cents)
            .sum();
        let unit_total_volume_cents: i64 = rows.iter().map(|(_, amount_cents)| *amount_cents).sum();

        Ok(PeriodVolume {
            period_start,
            period_end,
            member_volume_cents,
            unit_total_volume_cents,
        })
    }

    /// Moves a calculated surplus to approved-by-assembly, stamping the
    /// reviewer, the time and the assembly minutes reference. Lei 5.764 ties
    /// the distribution to registered minutes, so a blank reference is refused.
    /// The transition is a single guarded UPDATE (status = Calculated), so an
    /// already approved or distributed surplus can never be approved twice.
    pub async fn approve_by_assembly(
        &self,
        surplus_id: Uuid,
        approved_by: Uuid,
        assembly_minutes_reference: &str,
    ) -> AppResult<Surplus> {
        let reference = assembly_minutes_reference.trim().to_string();
        if reference.is_empty() {
            return Err(AppError::Validation(
                "the assembly minutes reference is required".to_string(),
            ));
        }
        // A minutes citation is short text, not a document body; the cap keeps
        // the reference from being used as free-form storage.
        if reference.chars().count() > 500 {
            return Err(AppError::Validation(
                "the assembly minutes reference is too long".to_string(),
            ));
        }

        let now = OffsetDateTime::now_utc();
        let decided = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    diesel::update(
                        surpluses::table
                            .find(surplus_id)
                            .filter(surpluses::status.eq(SurplusStatus::Calculated)),
                    )
                    .set((
                        surpluses::status.eq(SurplusStatus::ApprovedByAssembly),
                        surpluses::assembly_minutes_reference.eq(reference),
                        surpluses::approved_by.eq(approved_by),
                        surpluses::approved_at.eq(Some(now)),
                        surpluses::updated_at.eq(now),
                    ))
                    .returning(Surplus::as_returning())
                    .get_result::<Surplus>(conn)
                    .await
                })
            })
            .await;

        match decided {
            Ok(surplus) => Ok(surplus),
            // The guarded UPDATE matches no row both when the surplus is absent
            // and when it is no longer calculated; a single UPDATE cannot tell
            // the two apart, and both mean "this cannot be approved now".
            Err(diesel::result::Error::NotFound) => Err(AppError::Validation(
                "only a calculated surplus can be approved by the assembly".to_string(),
            )),
            Err(other) => Err(AppError::Database(other)),
        }
    }

    /// Distributes an approved surplus to its members' credit. A single
    /// transaction writes one `surplus_distributions` row per positive share,
    /// posts a `SurplusCredit` entry that moves each ledger through the shared
    /// mutual credit posting core, and moves the surplus to `Distributed`.
    /// Only an approved-by-assembly surplus can be distributed, and the
    /// guarded transition refuses a second distribution.
    pub async fn distribute(&self, surplus_id: Uuid, created_by: Uuid) -> AppResult<Surplus> {
        let surplus = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    surpluses::table
                        .find(surplus_id)
                        .first::<Surplus>(conn)
                        .await
                })
            })
            .await
            .map_err(|error| match error {
                diesel::result::Error::NotFound => AppError::NotFound("Surplus".to_string()),
                other => AppError::Database(other),
            })?;

        if surplus.status != SurplusStatus::ApprovedByAssembly {
            return Err(AppError::Validation(
                "only an approved surplus can be distributed".to_string(),
            ));
        }

        let shares = self.calculate_distribution(&surplus).await?;
        let now = OffsetDateTime::now_utc();

        self.db
            .run_transaction(move |conn| {
                Box::pin(async move {
                    for share in &shares {
                        // A zero share has no credit to post: financial entries
                        // require a positive amount, and an empty distribution
                        // row would misreport the split.
                        if share.amount_cents == 0 {
                            continue;
                        }

                        diesel::insert_into(surplus_distributions::table)
                            .values(&NewSurplusDistribution {
                                surplus_id,
                                member_id: share.member_id,
                                amount_cents: share.amount_cents,
                                paid_at: Some(now),
                            })
                            .execute(conn)
                            .await?;

                        post_normal_on_conn(
                            conn,
                            share.member_id,
                            FinancialEntryType::SurplusCredit,
                            share.amount_cents,
                            None,
                            None,
                            Some(surplus_id),
                            created_by,
                            Some(format!("Surplus {surplus_id}")),
                        )
                        .await?;
                    }

                    diesel::update(
                        surpluses::table
                            .find(surplus_id)
                            .filter(surpluses::status.eq(SurplusStatus::ApprovedByAssembly)),
                    )
                    .set((
                        surpluses::status.eq(SurplusStatus::Distributed),
                        surpluses::updated_at.eq(now),
                    ))
                    .returning(Surplus::as_returning())
                    .get_result::<Surplus>(conn)
                    .await
                    .map_err(|error| AppError::from_diesel(error, "Surplus"))
                })
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(seed: u128) -> Uuid {
        Uuid::from_u128(seed)
    }

    #[test]
    fn splits_an_even_total_equally() {
        let first_member = member(1);
        let second_member = member(2);
        let result = allocate_proportional(1000, &[(first_member, 1), (second_member, 1)]).unwrap();
        assert_eq!(result, vec![(first_member, 500), (second_member, 500)]);
    }

    #[test]
    fn splits_proportionally_to_the_weights() {
        let first_member = member(1);
        let second_member = member(2);
        let third_member = member(3);
        let result = allocate_proportional(
            1000,
            &[(first_member, 1), (second_member, 2), (third_member, 1)],
        )
        .unwrap();
        assert_eq!(
            result,
            vec![
                (first_member, 250),
                (second_member, 500),
                (third_member, 250)
            ]
        );
    }

    #[test]
    fn the_shares_sum_to_the_total_giving_the_remainder_to_the_first() {
        let first_member = member(1);
        let second_member = member(2);
        let third_member = member(3);
        // 100 over 3 does not divide evenly: the leftover cent goes to the
        // first member and the shares still add up to the exact total.
        let result = allocate_proportional(
            100,
            &[(first_member, 1), (second_member, 1), (third_member, 1)],
        )
        .unwrap();
        assert_eq!(result.iter().map(|(_, value)| *value).sum::<i64>(), 100);
        assert_eq!(
            result,
            vec![(first_member, 34), (second_member, 33), (third_member, 33)]
        );
    }

    #[test]
    fn a_zero_total_allocates_nothing_to_everyone() {
        let first_member = member(1);
        let second_member = member(2);
        let result = allocate_proportional(0, &[(first_member, 5), (second_member, 5)]).unwrap();
        assert_eq!(result, vec![(first_member, 0), (second_member, 0)]);
    }

    #[test]
    fn an_empty_weight_list_with_a_zero_total_allocates_nothing() {
        let result = allocate_proportional(0, &[]).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn a_zero_weight_member_receives_nothing() {
        let first_member = member(1);
        let second_member = member(2);
        let result = allocate_proportional(1000, &[(first_member, 0), (second_member, 1)]).unwrap();
        assert_eq!(result, vec![(first_member, 0), (second_member, 1000)]);
    }

    #[test]
    fn a_negative_total_is_refused() {
        let first_member = member(1);
        assert!(allocate_proportional(-1, &[(first_member, 1)]).is_err());
    }

    #[test]
    fn a_negative_weight_is_refused() {
        let first_member = member(1);
        assert!(allocate_proportional(100, &[(first_member, -1)]).is_err());
    }

    #[test]
    fn a_positive_total_with_no_weight_to_share_is_refused() {
        let first_member = member(1);
        assert!(allocate_proportional(100, &[(first_member, 0)]).is_err());
        assert!(allocate_proportional(100, &[]).is_err());
    }

    fn instant(rfc3339: &str) -> OffsetDateTime {
        OffsetDateTime::parse(rfc3339, &time::format_description::well_known::Rfc3339)
            .expect("valid rfc3339")
    }

    #[test]
    fn the_period_bounds_span_the_month_of_the_instant() {
        let (start, end) = current_period_bounds(instant("2027-01-15T10:30:00Z")).unwrap();
        assert_eq!(start, instant("2027-01-01T00:00:00Z"));
        assert_eq!(end, instant("2027-02-01T00:00:00Z"));
    }

    #[test]
    fn the_period_bounds_roll_over_to_the_next_year_in_december() {
        let (start, end) = current_period_bounds(instant("2026-12-31T23:59:59Z")).unwrap();
        assert_eq!(start, instant("2026-12-01T00:00:00Z"));
        assert_eq!(end, instant("2027-01-01T00:00:00Z"));
    }
}
