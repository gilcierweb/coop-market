import { describe, it, expect } from 'vitest'
import * as v from 'valibot'

import {
  DISCOUNT_MAX_PERCENT,
  DISCOUNT_MIN_PERCENT,
  buildProductFormSchema,
  buildProductPayload,
  buildProductUpdatePayload,
  computeMemberPriceCents,
  productFormInitialValues,
  productToFormValues,
} from '../../../app/utils/product-form'
import type { ProductFormValues } from '../../../app/utils/product-form'
import type { Product } from '../../../app/types/domain'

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

  it('accepts the full 0 to 50 discount range the application enforces', () => {
    for (const discount of [String(DISCOUNT_MIN_PERCENT), '14', '49', String(DISCOUNT_MAX_PERCENT)]) {
      const result = v.safeParse(
        buildProductFormSchema(translate),
        validValues({ discount_percent: discount }),
      )
      expect(result.success, `discount ${discount}`).toBe(true)
    }
  })

  it('rejects a discount outside the 0 to 50 range', () => {
    for (const discount of ['51', '-5']) {
      const result = v.safeParse(
        buildProductFormSchema(translate),
        validValues({ discount_percent: discount }),
      )
      expect(result.success, `discount ${discount}`).toBe(false)
    }
  })

  it('accepts a blank barcode and rejects one that is not 12 to 14 digits', () => {
    const blank = v.safeParse(buildProductFormSchema(translate), validValues({ barcode: '' }))
    expect(blank.success).toBe(true)

    for (const barcode of ['1234567890123', '123456789012', '12345678901234']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ barcode }))
      expect(result.success, `barcode ${barcode}`).toBe(true)
    }

    for (const barcode of ['12345678901', '123456789012345', '123456789012a', 'abc']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ barcode }))
      expect(result.success, `barcode ${barcode}`).toBe(false)
    }
  })

  it('accepts a blank cost and rejects a non-positive or fractional one', () => {
    const blank = v.safeParse(buildProductFormSchema(translate), validValues({ cost_price_cents: '' }))
    expect(blank.success).toBe(true)

    for (const cost of ['1', '500']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ cost_price_cents: cost }))
      expect(result.success, `cost ${cost}`).toBe(true)
    }

    for (const cost of ['0', '-100', '10.5']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ cost_price_cents: cost }))
      expect(result.success, `cost ${cost}`).toBe(false)
    }
  })

  it('accepts a blank expiry and rejects a malformed date shape', () => {
    const blank = v.safeParse(buildProductFormSchema(translate), validValues({ expires_on: '' }))
    expect(blank.success).toBe(true)

    const valid = v.safeParse(buildProductFormSchema(translate), validValues({ expires_on: '2027-06-30' }))
    expect(valid.success).toBe(true)

    // The form guards the YYYY-MM-DD shape the date input emits; calendar
    // validity (no month 13) is the server's Date::parse job.
    for (const expires of ['30/06/2027', 'amanhã', '2027-6-3']) {
      const result = v.safeParse(buildProductFormSchema(translate), validValues({ expires_on: expires }))
      expect(result.success, `expires ${expires}`).toBe(false)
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

describe('numeric input casting (Vue type=number v-model)', () => {
  it('accepts number values for every numeric field after Vue casts them', () => {
    // Regression for the critical form failure: after typing in a number
    // input Vue supplies a number, not the initial string.
    const raw = {
      ...validValues(),
      market_price_cents: 1500,
      discount_percent: 25,
      cost_price_cents: 900,
      stock_quantity: 12,
      min_stock_quantity: 3,
    }
    const result = v.safeParse(buildProductFormSchema(translate), raw)
    expect(result.success, result.success ? '' : JSON.stringify(result.issues)).toBe(true)
  })

  it('still rejects out-of-range numbers', () => {
    const raw = { ...validValues(), discount_percent: 90 }
    expect(v.safeParse(buildProductFormSchema(translate), raw).success).toBe(false)
    const negativePrice = { ...validValues(), market_price_cents: -10 }
    expect(v.safeParse(buildProductFormSchema(translate), negativePrice).success).toBe(false)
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

  it('sends the optional catalog fields as numbers or strings only when set', () => {
    const payload = buildProductPayload(
      validValues({
        description: 'Arroz agulhinha tipo 1',
        brand: 'Coop',
        barcode: '7891234567890',
        cost_price_cents: '700',
        expires_on: '2027-06-30',
      }),
    )
    expect(payload.description).toBe('Arroz agulhinha tipo 1')
    expect(payload.brand).toBe('Coop')
    expect(payload.barcode).toBe('7891234567890')
    expect(payload.cost_price_cents).toBe(700)
    expect(payload.expires_on).toBe('2027-06-30')
  })

  it('omits every blank optional field instead of sending empty strings', () => {
    const payload = buildProductPayload(validValues())
    for (const key of ['supplier_id', 'description', 'barcode', 'brand', 'expires_on', 'cost_price_cents']) {
      expect(key in payload, key).toBe(false)
    }
  })
})

describe('buildProductUpdatePayload', () => {
  it('matches the create payload without the stock balance', () => {
    const update = buildProductUpdatePayload(validValues())
    expect('stock_quantity' in update).toBe(false)
    expect(update).toEqual({
      unit_id: '11111111-1111-1111-1111-111111111111',
      category_id: '22222222-2222-2222-2222-222222222222',
      name: 'Arroz',
      unit_of_measure: 'Kg',
      market_price_cents: 1000,
      discount_percent: 20,
      min_stock_quantity: 0,
      status: 'Active',
    })
  })
})

describe('productToFormValues', () => {
  it('turns a persisted product into all-string form inputs', () => {
    const product: Product = {
      id: 'p1',
      unit_id: 'u1',
      category_id: 'c1',
      supplier_id: null,
      name: 'Arroz',
      description: null,
      unit_of_measure: 'Kg',
      market_price_cents: 1000,
      cost_price_cents: null,
      discount_percent: 20,
      barcode: null,
      brand: null,
      expires_on: null,
      stock_quantity: 7,
      min_stock_quantity: 3,
      status: 'Active',
      created_at: '2027-01-01T00:00:00Z',
      updated_at: '2027-01-02T00:00:00Z',
    }

    const values = productToFormValues(product)
    expect(values.market_price_cents).toBe('1000')
    expect(values.discount_percent).toBe('20')
    expect(values.stock_quantity).toBe('7')
    expect(values.min_stock_quantity).toBe('3')
    expect(values.supplier_id).toBe('')
    expect(values.cost_price_cents).toBe('')
    expect(values.expires_on).toBe('')
    expect(values.description).toBe('')
  })

  it('keeps nullable values as strings when present', () => {
    const product = {
      id: 'p1',
      unit_id: 'u1',
      category_id: 'c1',
      supplier_id: 's1',
      name: 'Feijão',
      description: 'tipo 1',
      unit_of_measure: 'Kg' as const,
      market_price_cents: 800,
      cost_price_cents: 600,
      discount_percent: 10,
      barcode: '7891234567890',
      brand: 'Coop',
      expires_on: '2027-12-31',
      stock_quantity: 1,
      min_stock_quantity: 1,
      status: 'Active' as const,
      created_at: '2027-01-01T00:00:00Z',
      updated_at: '2027-01-02T00:00:00Z',
    }

    const values = productToFormValues(product)
    expect(values.supplier_id).toBe('s1')
    expect(values.cost_price_cents).toBe('600')
    expect(values.expires_on).toBe('2027-12-31')
    expect(values.barcode).toBe('7891234567890')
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
