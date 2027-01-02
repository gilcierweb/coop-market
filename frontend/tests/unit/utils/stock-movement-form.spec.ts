import { describe, expect, it } from 'vitest'
import * as v from 'valibot'

import {
  MANUAL_MOVEMENT_TYPES,
  REFERENCE_NOTE_MAX_CHARS,
  buildStockMovementFormSchema,
  buildStockMovementPayload,
  stockMovementFormInitialValues,
} from '../../../app/utils/stock-movement-form'
import type { StockMovementFormValues } from '../../../app/utils/stock-movement-form'

const translate = (key: string) => `key:${key}`

function validValues(overrides: Partial<StockMovementFormValues> = {}): StockMovementFormValues {
  return {
    ...stockMovementFormInitialValues(),
    product_id: '11111111-1111-1111-1111-111111111111',
    movement_type: 'PurchaseReceipt',
    quantity: '10',
    ...overrides,
  }
}

describe('buildStockMovementFormSchema', () => {
  it('accepts a complete manual movement', () => {
    const result = v.safeParse(buildStockMovementFormSchema(translate), validValues())
    expect(result.success).toBe(true)
  })

  it('accepts every manual movement type and refuses the system ones', () => {
    for (const movementType of MANUAL_MOVEMENT_TYPES) {
      const result = v.safeParse(
        buildStockMovementFormSchema(translate),
        validValues({ movement_type: movementType }),
      )
      expect(result.success, movementType).toBe(true)
    }

    for (const movementType of ['OrderReserved', 'OrderReleased', '', 'Entry']) {
      const result = v.safeParse(
        buildStockMovementFormSchema(translate),
        validValues({ movement_type: movementType }),
      )
      expect(result.success, movementType).toBe(false)
    }
  })

  it('requires a product', () => {
    const result = v.safeParse(
      buildStockMovementFormSchema(translate),
      validValues({ product_id: '' }),
    )
    expect(result.success).toBe(false)
  })

  it('requires a positive whole quantity', () => {
    for (const quantity of ['1', '100']) {
      const result = v.safeParse(
        buildStockMovementFormSchema(translate),
        validValues({ quantity }),
      )
      expect(result.success, `quantity ${quantity}`).toBe(true)
    }

    for (const quantity of ['0', '-3', '1.5', 'abc', '']) {
      const result = v.safeParse(
        buildStockMovementFormSchema(translate),
        validValues({ quantity }),
      )
      expect(result.success, `quantity ${quantity}`).toBe(false)
    }
  })

  it('accepts a number quantity produced by Vue v-model on type=number inputs', () => {
    // Regression: Vue casts the input value to number after the first
    // keystroke, while the schema used to require a string, so every typed
    // movement silently failed validation.
    const raw = { ...validValues(), quantity: 5 }
    const result = v.safeParse(buildStockMovementFormSchema(translate), raw)
    expect(result.success).toBe(true)

    const badRaw = { ...validValues(), quantity: 0 }
    expect(v.safeParse(buildStockMovementFormSchema(translate), badRaw).success).toBe(false)
  })

  it('rejects an overlong note', () => {
    const tooLong = v.safeParse(
      buildStockMovementFormSchema(translate),
      validValues({ reference_note: 'a'.repeat(REFERENCE_NOTE_MAX_CHARS + 1) }),
    )
    expect(tooLong.success).toBe(false)

    const atLimit = v.safeParse(
      buildStockMovementFormSchema(translate),
      validValues({ reference_note: 'a'.repeat(REFERENCE_NOTE_MAX_CHARS) }),
    )
    expect(atLimit.success).toBe(true)
  })
})

describe('buildStockMovementPayload', () => {
  it('sends the quantity as a number with the exact contract keys', () => {
    const payload = buildStockMovementPayload(validValues())
    expect(payload).toEqual({
      product_id: '11111111-1111-1111-1111-111111111111',
      movement_type: 'PurchaseReceipt',
      quantity: 10,
    })
  })

  it('includes a trimmed note only when non-blank', () => {
    const withNote = buildStockMovementPayload(validValues({ reference_note: '  contagem  ' }))
    expect(withNote.reference_note).toBe('contagem')

    const blankNote = buildStockMovementPayload(validValues({ reference_note: '   ' }))
    expect('reference_note' in blankNote).toBe(false)
  })
})
