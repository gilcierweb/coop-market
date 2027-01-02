import { describe, it, expect } from 'vitest'
import * as v from 'valibot'

import {
  DISCOUNT_MAX_PERCENT,
  DISCOUNT_MIN_PERCENT,
  buildProductFormSchema,
  buildProductPayload,
  computeMemberPriceCents,
  productFormInitialValues,
} from '../../../app/utils/product-form'
import type { ProductFormValues } from '../../../app/utils/product-form'

// A translate function that answers the key itself, so an assertion reads the
// key the production code chose instead of a translated string.
const translate = (key: string) => `key:${key}`

function validValues(overrides: Partial<ProductFormValues> = {}): ProductFormValues {
  return {
    ...productFormInitialValues(),
    unit_id: '11111111-1111-1111-1111-111111111111',
    category_id: '22222222-2222-2222-2222-222222222222',
    name: 'Arroz',
    unit_of_measure: 'Kg',
    market_price_cents: '1000',
    discount_percent: '20',
    ...overrides,
  }
}

describe('buildProductFormSchema', () => {
  it('accepts a complete valid product', () => {
    const result = v.safeParse(buildProductFormSchema(translate), validValues())
    expect(result.success).toBe(true)
  })

  it('rejects a discount outside the 15 to 50 column range', () => {
    for (const discount of ['14', '51', '0', '-5']) {
      const result = v.safeParse(
        buildProductFormSchema(translate),
        validValues({ discount_percent: discount }),
      )
      expect(result.success, `discount ${discount}`).toBe(false)
    }
  })

  it('accepts the range boundaries the column allows', () => {
    for (const discount of [String(DISCOUNT_MIN_PERCENT), String(DISCOUNT_MAX_PERCENT)]) {
      const result = v.safeParse(
        buildProductFormSchema(translate),
        validValues({ discount_percent: discount }),
      )
      expect(result.success, `discount ${discount}`).toBe(true)
    }
  })

  it('rejects a market price of zero or a non-integer', () => {
    for (const price of ['0', '-100', 'abc', '10.5']) {
      const result = v.safeParse(
        buildProductFormSchema(translate),
        validValues({ market_price_cents: price }),
      )
      expect(result.success, `price ${price}`).toBe(false)
    }
  })

  it('rejects a blank name and a name over 255 characters', () => {
    for (const name of ['', '   ']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ name }))
      expect(result.success, `name "${name}"`).toBe(false)
    }
    const tooLong = v.safeParse(
      buildProductFormSchema(translate),
      validValues({ name: 'a'.repeat(256) }),
    )
    expect(tooLong.success).toBe(false)
  })

  it('rejects a missing required selection', () => {
    for (const key of ['unit_id', 'category_id', 'unit_of_measure', 'status'] as const) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ [key]: '' }))
      expect(result.success, `${key} empty`).toBe(false)
    }
  })

  it('allows a missing supplier and rejects a negative stock', () => {
    const withoutSupplier = v.safeParse(
      buildProductFormSchema(translate),
      validValues({ supplier_id: '' }),
    )
    expect(withoutSupplier.success).toBe(true)

    for (const key of ['stock_quantity', 'min_stock_quantity'] as const) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ [key]: '-1' }))
      expect(result.success, `${key} negative`).toBe(false)
    }
  })

  it('treats an empty stock as the column default instead of failing', () => {
    const result = v.safeParse(
      buildProductFormSchema(translate),
      validValues({ stock_quantity: '', min_stock_quantity: '' }),
    )
    expect(result.success).toBe(true)
  })
})

describe('buildProductPayload', () => {
  it('sends exactly the NewProduct shape with numbers as numbers', () => {
    const payload = buildProductPayload(validValues())
    expect(payload).toEqual({
      unit_id: '11111111-1111-1111-1111-111111111111',
      category_id: '22222222-2222-2222-2222-222222222222',
      name: 'Arroz',
      unit_of_measure: 'Kg',
      market_price_cents: 1000,
      discount_percent: 20,
      stock_quantity: 0,
      min_stock_quantity: 0,
      status: 'Active',
    })
    expect(Object.keys(payload).sort()).toEqual(
      [
        'category_id',
        'discount_percent',
        'market_price_cents',
        'min_stock_quantity',
        'name',
        'status',
        'stock_quantity',
        'unit_id',
        'unit_of_measure',
      ].sort(),
    )
  })

  it('omits the supplier when blank instead of sending an empty string', () => {
    const payload = buildProductPayload(validValues({ supplier_id: '' }))
    expect('supplier_id' in payload).toBe(false)
  })

  it('includes the supplier when chosen', () => {
    const payload = buildProductPayload(validValues({ supplier_id: '33333333-3333-3333-3333-333333333333' }))
    expect(payload.supplier_id).toBe('33333333-3333-3333-3333-333333333333')
  })

  it('trims the name and maps an empty stock to zero', () => {
    const payload = buildProductPayload(
      validValues({ name: '  Feijão  ', stock_quantity: '', min_stock_quantity: '5' }),
    )
    expect(payload.name).toBe('Feijão')
    expect(payload.stock_quantity).toBe(0)
    expect(payload.min_stock_quantity).toBe(5)
  })
})

describe('computeMemberPriceCents', () => {
  it('mirrors the generated column with integer truncation', () => {
    expect(computeMemberPriceCents(1000, 20)).toBe(800)
    // 999 * 15 / 100 = 149.85; PostgreSQL truncates to 149.
    expect(computeMemberPriceCents(999, 15)).toBe(850)
    expect(computeMemberPriceCents(1000, 0)).toBe(1000)
  })

  it('returns null while the inputs are not a valid price and discount', () => {
    expect(computeMemberPriceCents('', '20')).toBeNull()
    expect(computeMemberPriceCents(0, 20)).toBeNull()
    expect(computeMemberPriceCents('abc', 20)).toBeNull()
    expect(computeMemberPriceCents(1000, 'abc')).toBeNull()
    expect(computeMemberPriceCents(1000, -1)).toBeNull()
  })
})
