import type {
  PortalStatementEntry,
  PortalStatementEntryType,
} from '~/types/domain'

/**
 * Ledger entry types serialize as their Rust variant names. The dictionary
 * lives in the portal locale files under portal.statement.entryType.*.
 */
export const ENTRY_TYPE_LABEL_KEYS: Record<PortalStatementEntryType, string> = {
  PurchaseDebit: 'portal.statement.entryType.PurchaseDebit',
  PaymentCredit: 'portal.statement.entryType.PaymentCredit',
  Reversal: 'portal.statement.entryType.Reversal',
  AdjustmentCredit: 'portal.statement.entryType.AdjustmentCredit',
  AdjustmentDebit: 'portal.statement.entryType.AdjustmentDebit',
  SurplusCredit: 'portal.statement.entryType.SurplusCredit',
}

export function entryTypeLabelKey(entryType: PortalStatementEntryType | string): string {
  return (
    ENTRY_TYPE_LABEL_KEYS[entryType as PortalStatementEntryType]
    ?? 'portal.statement.entryType.Unknown'
  )
}

const DEBIT_TYPES: ReadonlySet<PortalStatementEntryType> = new Set([
  'PurchaseDebit',
  'AdjustmentDebit',
])

/**
 * Signed balance delta of one entry, mirroring the backend derivation so the
 * list and the derived total agree. A reversal carries the opposite delta of
 * the entry it reverses; when that original is not in the statement the delta
 * falls back to zero instead of guessing a sign.
 */
export function entryDeltaCents(
  entry: PortalStatementEntry,
  entries: readonly PortalStatementEntry[],
): number {
  if (entry.entry_type === 'Reversal') {
    const original = entries.find((item) => item.id === entry.reverses_entry_id)
    if (!original) return 0
    return DEBIT_TYPES.has(original.entry_type) ? entry.amount_cents : -entry.amount_cents
  }
  return DEBIT_TYPES.has(entry.entry_type) ? -entry.amount_cents : entry.amount_cents
}
