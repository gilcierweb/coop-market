import { describe, expect, it } from 'vitest'

import {
  entryDeltaCents,
  entryTypeLabelKey,
} from '~/utils/portal-statement'
import type { PortalStatementEntry, PortalStatementEntryType } from '~/types/domain'

function entry(
  entry_type: PortalStatementEntryType,
  amount_cents: number,
  overrides: Partial<PortalStatementEntry> = {},
): PortalStatementEntry {
  return {
    id: `entry-${entry_type}-${amount_cents}`,
    member_id: 'member-1',
    order_id: null,
    payment_id: null,
    surplus_id: null,
    reverses_entry_id: null,
    entry_type,
    amount_cents,
    reference_note: null,
    created_by: 'user-1',
    created_at: '2026-12-31T00:00:00Z',
    ...overrides,
  }
}

describe('entryTypeLabelKey', () => {
  it('maps every backend variant to a namespaced i18n key', () => {
    expect(entryTypeLabelKey('PurchaseDebit')).toBe('portal.statement.entryType.PurchaseDebit')
    expect(entryTypeLabelKey('PaymentCredit')).toBe('portal.statement.entryType.PaymentCredit')
    expect(entryTypeLabelKey('Reversal')).toBe('portal.statement.entryType.Reversal')
    expect(entryTypeLabelKey('AdjustmentCredit')).toBe(
      'portal.statement.entryType.AdjustmentCredit',
    )
    expect(entryTypeLabelKey('AdjustmentDebit')).toBe(
      'portal.statement.entryType.AdjustmentDebit',
    )
    expect(entryTypeLabelKey('SurplusCredit')).toBe('portal.statement.entryType.SurplusCredit')
  })

  it('falls back to the unknown label for a type the frontend does not know yet', () => {
    expect(entryTypeLabelKey('FutureType')).toBe('portal.statement.entryType.Unknown')
  })
})

describe('entryDeltaCents', () => {
  it('signs debits negative and credits positive', () => {
    expect(entryDeltaCents(entry('PurchaseDebit', 5000), [])).toBe(-5000)
    expect(entryDeltaCents(entry('PaymentCredit', 2000), [])).toBe(2000)
    expect(entryDeltaCents(entry('SurplusCredit', 300), [])).toBe(300)
    expect(entryDeltaCents(entry('AdjustmentDebit', 100), [])).toBe(-100)
    expect(entryDeltaCents(entry('AdjustmentCredit', 100), [])).toBe(100)
  })

  it('signs a reversal against the delta of the entry it reverses', () => {
    const original = entry('PurchaseDebit', 5000)
    const reversal = entry('Reversal', 5000, { reverses_entry_id: original.id })

    // Reversing a debit restores the balance: positive delta.
    expect(entryDeltaCents(reversal, [original])).toBe(5000)

    const paidOriginal = entry('PaymentCredit', 2000)
    const paidReversal = entry('Reversal', 2000, { reverses_entry_id: paidOriginal.id })
    expect(entryDeltaCents(paidReversal, [paidOriginal])).toBe(-2000)
  })

  it('treats a reversal with an unknown original as zero', () => {
    const orphan = entry('Reversal', 5000, { reverses_entry_id: 'missing' })
    expect(entryDeltaCents(orphan, [])).toBe(0)
  })
})
