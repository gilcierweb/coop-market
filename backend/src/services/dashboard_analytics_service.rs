//! Aggregations for the admin and member dashboards.
//!
//! The admin dashboard charts orders and members; the portal dashboard charts
//! the member's own orders and credit balance. Every aggregation runs server
//! side so the charts stay correct as the tables grow: bounded windows are
//! bucketed in Rust (the house pattern for period sums, as in the surplus
//! criterion) and whole-table distributions use typed `GROUP BY` queries.

use std::collections::HashMap;

use diesel::{ExpressionMethods, QueryDsl};
use diesel_async::RunQueryDsl;
use serde::Serialize;
use time::{Date, Duration, Month, OffsetDateTime, UtcOffset};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{financial_entries, members, orders};
use crate::errors::{AppError, AppResult};
use crate::models::financial_entry::{FinancialEntry, FinancialEntryType};
use crate::models::member::MemberStatus;
use crate::models::order::OrderStatus;
use crate::services::mutual_credit_service::computed_balance_cents;

/// One order status and how many orders carry it. Statuses with no orders
/// are absent, so a donut never shows an empty slice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OrderStatusCount {
    pub status: OrderStatus,
    pub count: i64,
}

/// One member status and how many members carry it. Statuses with no members
/// are absent, so a donut never shows an empty slice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MemberStatusCount {
    pub status: MemberStatus,
    pub count: i64,
}

/// Orders placed on one UTC day. The window is zero-filled so the chart
/// series is complete even on days without orders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DayCount {
    /// ISO date of the UTC day, e.g. "2027-01-02".
    pub date: String,
    pub count: i64,
}

/// Revenue of one UTC day. Revenue counts confirmed and picked-up orders
/// only: an open order is an unpaid commitment and a cancelled one never
/// became revenue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DayRevenue {
    pub date: String,
    pub revenue_cents: i64,
}

/// One calendar month of a member's orders. `month` is the first day of the
/// month, so the values stay sortable and parseable. Totals and counts
/// exclude cancelled orders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct MonthTotal {
    pub month: String,
    pub total_cents: i64,
    pub count: i64,
}

/// End-of-day credit balance of one UTC day. A day without entries carries
/// the previous balance forward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct CreditBalancePoint {
    pub date: String,
    pub balance_cents: i64,
}

/// Admin orders dashboard payload: per-day activity and revenue for the
/// requested window, plus the all-time status distribution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct OrdersAnalytics {
    pub window_days: i64,
    pub orders_per_day: Vec<DayCount>,
    pub revenue_per_day: Vec<DayRevenue>,
    pub orders_by_status: Vec<OrderStatusCount>,
}

/// Member orders dashboard payload: per-month totals for the requested
/// window, plus the member's all-time status distribution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PortalOrdersAnalytics {
    pub window_months: i64,
    pub orders_per_month: Vec<MonthTotal>,
    pub orders_by_status: Vec<OrderStatusCount>,
}

/// One order row of the window query: when it was created, its status and
/// its total, the three fields the day and month buckets need.
type OrderWindowRow = (OffsetDateTime, OrderStatus, i64);

/// One status distribution row: the status and how many rows carry it.
type StatusRow = (OrderStatus, i64);

pub struct DashboardAnalyticsService {
    db: DBPool,
}

impl DashboardAnalyticsService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    /// Admin orders analytics: per-day order counts and revenue for the last
    /// `window_days` UTC days, zero-filled, plus the all-time status
    /// distribution. The per-day count keeps every order (placement
    /// activity); revenue and the status commentary follow the revenue rule
    /// documented on `DayRevenue`.
    pub async fn admin_orders_analytics(&self, window_days: i64) -> AppResult<OrdersAnalytics> {
        let window_start = utc_day_window_start(window_days);
        let (rows, by_status): (Vec<OrderWindowRow>, Vec<StatusRow>) = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    let rows = orders::table
                        .filter(orders::created_at.ge(window_start))
                        .select((
                            orders::created_at,
                            orders::status,
                            orders::total_amount_cents,
                        ))
                        .load::<(OffsetDateTime, OrderStatus, i64)>(conn)
                        .await?;
                    let by_status = orders::table
                        .group_by(orders::status)
                        .select((orders::status, diesel::dsl::count(orders::id)))
                        .load::<(OrderStatus, i64)>(conn)
                        .await?;
                    Ok((rows, by_status))
                })
            })
            .await
            .map_err(AppError::Database)?;

        let mut counts_by_day: HashMap<Date, i64> = HashMap::new();
        let mut revenue_by_day: HashMap<Date, i64> = HashMap::new();
        for (created_at, status, total_cents) in &rows {
            let day = created_at.date();
            *counts_by_day.entry(day).or_insert(0) += 1;
            if matches!(status, OrderStatus::Confirmed | OrderStatus::PickedUp) {
                *revenue_by_day.entry(day).or_insert(0) += *total_cents;
            }
        }

        let orders_per_day: Vec<DayCount> = (0..window_days)
            .map(|offset| {
                let date = window_start.saturating_add(Duration::days(offset)).date();
                DayCount {
                    date: date.to_string(),
                    count: counts_by_day.get(&date).copied().unwrap_or(0),
                }
            })
            .collect();

        let revenue_per_day: Vec<DayRevenue> = (0..window_days)
            .map(|offset| {
                let date = window_start.saturating_add(Duration::days(offset)).date();
                DayRevenue {
                    date: date.to_string(),
                    revenue_cents: revenue_by_day.get(&date).copied().unwrap_or(0),
                }
            })
            .collect();

        let mut orders_by_status: Vec<OrderStatusCount> = by_status
            .into_iter()
            .map(|(status, count)| OrderStatusCount { status, count })
            .collect();
        orders_by_status.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then_with(|| left.status.as_i16().cmp(&right.status.as_i16()))
        });

        Ok(OrdersAnalytics {
            window_days,
            orders_per_day,
            revenue_per_day,
            orders_by_status,
        })
    }

    /// Member counts per status, all-time, for the admin dashboard donut.
    pub async fn members_by_status(&self) -> AppResult<Vec<MemberStatusCount>> {
        let rows: Vec<(MemberStatus, i64)> = self
            .db
            .run(|conn| {
                Box::pin(async move {
                    members::table
                        .group_by(members::status)
                        .select((members::status, diesel::dsl::count(members::id)))
                        .load::<(MemberStatus, i64)>(conn)
                        .await
                })
            })
            .await
            .map_err(AppError::Database)?;

        let mut counts: Vec<MemberStatusCount> = rows
            .into_iter()
            .map(|(status, count)| MemberStatusCount { status, count })
            .collect();
        counts.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then_with(|| left.status.as_i16().cmp(&right.status.as_i16()))
        });
        Ok(counts)
    }

    /// Member orders analytics: per-calendar-month totals and counts for the
    /// last `window_months` months, zero-filled, plus the member's all-time
    /// status distribution. Cancelled orders are excluded from the monthly
    /// totals: they never became committed spending.
    pub async fn portal_orders_analytics(
        &self,
        member_id: Uuid,
        window_months: i64,
    ) -> AppResult<PortalOrdersAnalytics> {
        if window_months < 1 {
            return Ok(PortalOrdersAnalytics {
                window_months,
                orders_per_month: Vec::new(),
                orders_by_status: Vec::new(),
            });
        }
        let months = month_window(window_months);
        let window_start = month_first_day(months[0].0, months[0].1)?;

        let (rows, by_status): (Vec<OrderWindowRow>, Vec<StatusRow>) = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    let rows = orders::table
                        .filter(orders::member_id.eq(member_id))
                        .filter(orders::created_at.ge(window_start))
                        .select((
                            orders::created_at,
                            orders::status,
                            orders::total_amount_cents,
                        ))
                        .load::<(OffsetDateTime, OrderStatus, i64)>(conn)
                        .await?;
                    let by_status = orders::table
                        .filter(orders::member_id.eq(member_id))
                        .group_by(orders::status)
                        .select((orders::status, diesel::dsl::count(orders::id)))
                        .load::<(OrderStatus, i64)>(conn)
                        .await?;
                    Ok((rows, by_status))
                })
            })
            .await
            .map_err(AppError::Database)?;

        let mut totals_by_month: HashMap<(i32, Month), (i64, i64)> = HashMap::new();
        for (created_at, status, total_cents) in &rows {
            if *status == OrderStatus::Cancelled {
                continue;
            }
            let entry = totals_by_month
                .entry((created_at.year(), created_at.month()))
                .or_insert((0, 0));
            entry.0 += *total_cents;
            entry.1 += 1;
        }

        let month_starts: Vec<String> = months
            .iter()
            .map(|(year, month)| {
                month_first_day(*year, *month).map(|start| start.date().to_string())
            })
            .collect::<AppResult<Vec<String>>>()?;

        let orders_per_month: Vec<MonthTotal> = month_starts
            .iter()
            .zip(&months)
            .map(|(month_label, (year, month))| {
                let (total_cents, count) = totals_by_month
                    .get(&(*year, *month))
                    .copied()
                    .unwrap_or((0, 0));
                MonthTotal {
                    month: month_label.clone(),
                    total_cents,
                    count,
                }
            })
            .collect();

        let mut orders_by_status: Vec<OrderStatusCount> = by_status
            .into_iter()
            .map(|(status, count)| OrderStatusCount { status, count })
            .collect();
        orders_by_status.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then_with(|| left.status.as_i16().cmp(&right.status.as_i16()))
        });

        Ok(PortalOrdersAnalytics {
            window_months,
            orders_per_month,
            orders_by_status,
        })
    }

    /// End-of-day credit balance for the last `window_months` months, up to
    /// today. The opening balance folds every entry before the window, so the
    /// series is the member's true balance at each day's end, not a series
    /// reset at the window.
    pub async fn credit_balance_history(
        &self,
        member_id: Uuid,
        window_months: i64,
    ) -> AppResult<Vec<CreditBalancePoint>> {
        if window_months < 1 {
            return Ok(Vec::new());
        }
        let months = month_window(window_months);
        let window_start = month_first_day(months[0].0, months[0].1)?;

        let entries: Vec<FinancialEntry> = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    financial_entries::table
                        .filter(financial_entries::member_id.eq(member_id))
                        .order(financial_entries::created_at.asc())
                        .load::<FinancialEntry>(conn)
                        .await
                })
            })
            .await
            .map_err(AppError::Database)?;

        // The reversal chain resolves against every entry of the member,
        // including ones before the window: a reversal inside the window may
        // point at an original outside it.
        let original_types: HashMap<Uuid, FinancialEntryType> = entries
            .iter()
            .map(|entry| (entry.id, entry.entry_type))
            .collect();
        let (prior_entries, window_entries): (Vec<FinancialEntry>, Vec<FinancialEntry>) = entries
            .into_iter()
            .partition(|entry| entry.created_at < window_start);

        let mut balance = computed_balance_cents(&prior_entries)?;

        let mut deltas_by_day: HashMap<Date, i64> = HashMap::new();
        for entry in &window_entries {
            let original_type = if entry.entry_type == FinancialEntryType::Reversal {
                entry
                    .reverses_entry_id
                    .and_then(|original_id| original_types.get(&original_id).copied())
            } else {
                None
            };
            let delta = entry.balance_delta_cents(original_type).ok_or_else(|| {
                AppError::Internal("financial entry has an inconsistent reversal chain".to_string())
            })?;
            *deltas_by_day.entry(entry.created_at.date()).or_insert(0) += delta;
        }

        let today = OffsetDateTime::now_utc().date();
        let mut cursor = window_start;
        let mut points = Vec::new();
        while cursor.date() <= today {
            let day = cursor.date();
            balance += deltas_by_day.get(&day).copied().unwrap_or(0);
            points.push(CreditBalancePoint {
                date: day.to_string(),
                balance_cents: balance,
            });
            cursor = cursor.saturating_add(Duration::days(1));
        }
        Ok(points)
    }
}

/// The UTC midnight that starts the `window_days`-day window ending today.
fn utc_day_window_start(window_days: i64) -> OffsetDateTime {
    OffsetDateTime::now_utc()
        .saturating_sub(Duration::days(window_days - 1))
        .date()
        .midnight()
        .assume_offset(UtcOffset::UTC)
}

/// The `(year, month)` pairs of the last `window_months` months, oldest
/// first, with the current month last.
fn month_window(window_months: i64) -> Vec<(i32, Month)> {
    month_window_from(OffsetDateTime::now_utc(), window_months)
}

/// The month window of a fixed instant, so the year wrap across January has
/// unit tests at known dates.
fn month_window_from(now: OffsetDateTime, window_months: i64) -> Vec<(i32, Month)> {
    let mut months = Vec::with_capacity(window_months.max(0) as usize);
    for offset in (0..window_months).rev() {
        let mut month = now.month();
        let mut year = now.year();
        for _ in 0..offset {
            // Stepping back out of January lands in December of the previous
            // year, so the year decrements before the step, not after.
            if month == Month::January {
                year -= 1;
            }
            month = month.previous();
        }
        months.push((year, month));
    }
    months
}

/// The UTC midnight that starts a calendar month.
fn month_first_day(year: i32, month: Month) -> AppResult<OffsetDateTime> {
    Date::from_calendar_date(year, month, 1)
        .map(|date| date.midnight().assume_offset(UtcOffset::UTC))
        .map_err(|_| AppError::Internal("invalid month start".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn instant(rfc3339: &str) -> OffsetDateTime {
        OffsetDateTime::parse(rfc3339, &time::format_description::well_known::Rfc3339)
            .expect("valid rfc3339")
    }

    #[test]
    fn the_month_window_steps_back_within_the_year() {
        let window = month_window_from(instant("2027-03-15T10:30:00Z"), 3);
        assert_eq!(
            window,
            vec![
                (2027, Month::January),
                (2027, Month::February),
                (2027, Month::March),
            ]
        );
    }

    #[test]
    fn the_month_window_wraps_the_year_when_stepping_back_out_of_january() {
        let window = month_window_from(instant("2027-01-10T00:00:00Z"), 6);
        assert_eq!(
            window,
            vec![
                (2026, Month::August),
                (2026, Month::September),
                (2026, Month::October),
                (2026, Month::November),
                (2026, Month::December),
                (2027, Month::January),
            ]
        );
    }

    #[test]
    fn the_month_window_wraps_the_year_when_stepping_back_from_february() {
        let window = month_window_from(instant("2027-02-28T00:00:00Z"), 4);
        assert_eq!(
            window,
            vec![
                (2026, Month::November),
                (2026, Month::December),
                (2027, Month::January),
                (2027, Month::February),
            ]
        );
    }

    #[test]
    fn a_zero_month_window_is_empty() {
        assert!(month_window_from(instant("2027-01-10T00:00:00Z"), 0).is_empty());
    }
}
