//! Mutual credit domain service.
//!
//! A posting changes two tables that must agree: it appends an immutable
//! `financial_entries` row and moves `credit_ledgers.balance_cents` by the
//! entry's signed delta. Both writes run in one transaction, so a posting that
//! crosses the member's limit rolls the entry back as well. The sign rules and
//! the reversal semantics live on the models (`FinancialEntry` and
//! `CreditLedger`); this service owns the transaction and the limit decision.

use std::collections::HashMap;

use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::RunQueryDsl;
use time::OffsetDateTime;
use uuid::Uuid;

use crate::DBPool;
use crate::DbPoolExt;
use crate::db::schema::{credit_ledgers, financial_entries};
use crate::errors::{AppError, AppResult};
use crate::models::credit_ledger::CreditLedger;
use crate::models::financial_entry::{FinancialEntry, FinancialEntryType, NewFinancialEntry};

/// One committed posting: the immutable entry and the resulting ledger state.
#[derive(Debug, Clone)]
pub struct PostedEntry {
    pub entry: FinancialEntry,
    pub ledger: CreditLedger,
}

/// Result of comparing the stored ledger balance with the sum of every
/// financial entry's signed delta.
#[derive(Debug, Clone)]
pub struct ReconciliationReport {
    pub member_id: Uuid,
    pub ledger_balance_cents: i64,
    pub computed_balance_cents: i64,
    pub entry_count: i64,
    pub matches: bool,
}

pub struct MutualCreditService {
    db: DBPool,
}

impl MutualCreditService {
    pub fn new(db: DBPool) -> Self {
        Self { db }
    }

    /// Appends a purchase debit. A debit moves the balance negative and is
    /// refused when the resulting balance would cross the granted limit.
    pub async fn debit_purchase(
        &self,
        member_id: Uuid,
        amount_cents: i64,
        order_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<PostedEntry> {
        self.post_normal(
            member_id,
            FinancialEntryType::PurchaseDebit,
            amount_cents,
            order_id,
            None,
            created_by,
            reference_note,
        )
        .await
    }

    /// Appends a payment credit (debt repayment), moving the balance positive.
    pub async fn credit_payment(
        &self,
        member_id: Uuid,
        amount_cents: i64,
        payment_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<PostedEntry> {
        self.post_normal(
            member_id,
            FinancialEntryType::PaymentCredit,
            amount_cents,
            None,
            payment_id,
            created_by,
            reference_note,
        )
        .await
    }

    // The seven fields are the entry's own columns plus its actor; grouping
    // them into a struct would only move the same list to the two callers.
    #[allow(clippy::too_many_arguments)]
    async fn post_normal(
        &self,
        member_id: Uuid,
        entry_type: FinancialEntryType,
        amount_cents: i64,
        order_id: Option<Uuid>,
        payment_id: Option<Uuid>,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<PostedEntry> {
        if amount_cents <= 0 {
            return Err(AppError::Validation(
                "financial entry amount must be positive".to_string(),
            ));
        }

        self.db
            .run_transaction(move |conn| {
                Box::pin(post_normal_on_conn(
                    conn,
                    member_id,
                    entry_type,
                    amount_cents,
                    order_id,
                    payment_id,
                    None,
                    created_by,
                    reference_note,
                ))
            })
            .await
    }

    /// Appends a reversal of exactly one original entry. The reversal carries
    /// the opposite signed delta of the original; an entry can be reversed
    /// once and a reversal cannot itself be reversed.
    pub async fn reverse_entry(
        &self,
        original_entry_id: Uuid,
        created_by: Uuid,
        reference_note: Option<String>,
    ) -> AppResult<PostedEntry> {
        self.db
            .run_transaction(move |conn| {
                Box::pin(reverse_on_conn(
                    conn,
                    original_entry_id,
                    created_by,
                    reference_note,
                ))
            })
            .await
    }

    /// Compares the stored ledger balance with the sum of every entry delta.
    /// Read-only: it reports drift instead of mutating the ledger.
    pub async fn reconcile(&self, member_id: Uuid) -> AppResult<ReconciliationReport> {
        // The pool `run` closure speaks Diesel errors only, so fetch the rows
        // there and apply the domain checks in this function's AppError scope.
        let (ledger, entries) = self
            .db
            .run(move |conn| {
                Box::pin(async move {
                    let ledger = credit_ledgers::table
                        .filter(credit_ledgers::member_id.eq(member_id))
                        .first::<CreditLedger>(conn)
                        .await
                        .optional()?;

                    let entries = financial_entries::table
                        .filter(financial_entries::member_id.eq(member_id))
                        .order(financial_entries::created_at.asc())
                        .load::<FinancialEntry>(conn)
                        .await?;

                    Ok((ledger, entries))
                })
            })
            .await?;

        let ledger = ledger.ok_or_else(|| AppError::NotFound("CreditLedger".to_string()))?;
        let computed_balance = computed_balance_cents(&entries)?;

        Ok(ReconciliationReport {
            member_id,
            ledger_balance_cents: ledger.balance_cents,
            computed_balance_cents: computed_balance,
            entry_count: entries.len() as i64,
            matches: ledger.balance_cents == computed_balance,
        })
    }
}

/// Sums every entry delta into the derived credit balance. The ledger row is
/// only a projection, so this is the single source of truth for what a member
/// owes; the reconciliation report and the portal statement share it.
pub fn computed_balance_cents(entries: &[FinancialEntry]) -> AppResult<i64> {
    let original_types: HashMap<Uuid, FinancialEntryType> = entries
        .iter()
        .map(|entry| (entry.id, entry.entry_type))
        .collect();

    let mut computed_balance = 0_i64;
    for entry in entries {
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
        computed_balance += delta;
    }

    Ok(computed_balance)
}

/// Normal (non-reversal) posting core on a caller-provided connection. The
/// order service calls this inside its own transaction so the order, stock
/// movements and credit posting commit together.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn post_normal_on_conn(
    conn: &mut diesel_async::AsyncPgConnection,
    member_id: Uuid,
    entry_type: FinancialEntryType,
    amount_cents: i64,
    order_id: Option<Uuid>,
    payment_id: Option<Uuid>,
    surplus_id: Option<Uuid>,
    created_by: Uuid,
    reference_note: Option<String>,
) -> AppResult<PostedEntry> {
    // The amount invariant lives here so every posting path (order, payment,
    // surplus) fails with a clean error instead of a CHECK violation.
    if amount_cents <= 0 {
        return Err(AppError::Validation(
            "financial entry amount must be positive".to_string(),
        ));
    }

    let ledger = lock_ledger(conn, member_id).await?;

    let new_entry = NewFinancialEntry {
        member_id,
        order_id,
        payment_id,
        surplus_id,
        reverses_entry_id: None,
        entry_type,
        amount_cents,
        reference_note,
        created_by,
    };
    let entry = diesel::insert_into(financial_entries::table)
        .values(&new_entry)
        .returning(FinancialEntry::as_returning())
        .get_result(conn)
        .await?;

    let delta = entry
        .balance_delta_cents(None)
        .ok_or_else(|| AppError::Internal("entry has no balance delta".to_string()))?;
    let new_balance = ledger.balance_cents + delta;
    ensure_within_limit(&ledger, new_balance)?;

    let updated = update_balance(conn, ledger.id, new_balance).await?;
    Ok(PostedEntry {
        entry,
        ledger: updated,
    })
}

/// Reversal core on a caller-provided connection, used by order cancellation.
pub(crate) async fn reverse_on_conn(
    conn: &mut diesel_async::AsyncPgConnection,
    original_entry_id: Uuid,
    created_by: Uuid,
    reference_note: Option<String>,
) -> AppResult<PostedEntry> {
    let original = financial_entries::table
        .find(original_entry_id)
        .first::<FinancialEntry>(conn)
        .await
        .map_err(|error| AppError::from_diesel(error, "FinancialEntry"))?;

    if original.entry_type == FinancialEntryType::Reversal {
        return Err(AppError::Validation(
            "a reversal cannot be reversed".to_string(),
        ));
    }

    let already_reversed = financial_entries::table
        .filter(financial_entries::reverses_entry_id.eq(original_entry_id))
        .first::<FinancialEntry>(conn)
        .await
        .optional()?;
    if already_reversed.is_some() {
        return Err(AppError::Conflict(
            "financial entry already reversed".to_string(),
        ));
    }

    let ledger = lock_ledger(conn, original.member_id).await?;

    let reversal_entry = NewFinancialEntry {
        member_id: original.member_id,
        order_id: original.order_id,
        payment_id: original.payment_id,
        surplus_id: original.surplus_id,
        reverses_entry_id: Some(original.id),
        entry_type: FinancialEntryType::Reversal,
        amount_cents: original.amount_cents,
        reference_note,
        created_by,
    };
    let entry = diesel::insert_into(financial_entries::table)
        .values(&reversal_entry)
        .returning(FinancialEntry::as_returning())
        .get_result(conn)
        .await?;

    let delta = entry
        .balance_delta_cents(Some(original.entry_type))
        .ok_or_else(|| AppError::Internal("reversal has no balance delta".to_string()))?;
    let new_balance = ledger.balance_cents + delta;
    ensure_within_limit(&ledger, new_balance)?;

    let updated = update_balance(conn, ledger.id, new_balance).await?;
    Ok(PostedEntry {
        entry,
        ledger: updated,
    })
}

/// Locks the member's ledger row for the duration of the transaction so
/// concurrent postings cannot both pass the limit check on the same balance.
async fn lock_ledger(
    conn: &mut diesel_async::AsyncPgConnection,
    member_id: Uuid,
) -> AppResult<CreditLedger> {
    credit_ledgers::table
        .filter(credit_ledgers::member_id.eq(member_id))
        .for_update()
        .first::<CreditLedger>(conn)
        .await
        .map_err(|error| AppError::from_diesel(error, "CreditLedger"))
}

fn ensure_within_limit(ledger: &CreditLedger, new_balance: i64) -> AppResult<()> {
    if new_balance < -ledger.credit_limit_cents {
        return Err(AppError::Validation(
            "mutual credit limit exceeded".to_string(),
        ));
    }
    Ok(())
}

async fn update_balance(
    conn: &mut diesel_async::AsyncPgConnection,
    ledger_id: Uuid,
    new_balance: i64,
) -> AppResult<CreditLedger> {
    diesel::update(credit_ledgers::table.find(ledger_id))
        .set((
            credit_ledgers::balance_cents.eq(new_balance),
            credit_ledgers::updated_at.eq(OffsetDateTime::now_utc()),
        ))
        .returning(CreditLedger::as_returning())
        .get_result(conn)
        .await
        .map_err(Into::into)
}
