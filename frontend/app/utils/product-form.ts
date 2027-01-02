import * as v from 'valibot'

// The product registration contract. The schema and payload builder live here,
// away from the component, so the validation rules and the exact shape sent to
// `POST /admin/products` are unit-testable without mounting Nuxt.

/** Translate function shape the schema builder needs; vue-i18n `t` fits. */
export type Translate = (key: string, named?: Record<string, unknown>) => string

// The backend UnitOfMeasure and ProductStatus variant names: the wire format
// the API deserializes (the smallint enum serde uses variant names, not labels).
export const UNIT_OF_MEASURE_VALUES = [
  'Kg',
  'G',
  'Literal',
  'Milliliter',
  'Unit',
  'Pack',
  'Dozen',
  'Box',
] as const

export const PRODUCT_STATUS_VALUES = ['Active', 'Inactive'] as const

// The products table CHECK is `discount_percent BETWEEN 15 AND 50`; the form
// mirrors it so the rejection happens before the request, with a readable
// message instead of a database error.
export const DISCOUNT_MIN_PERCENT = 15
export const DISCOUNT_MAX_PERCENT = 50

export type ProductFormValues = {
  unit_id: string
  category_id: string
  supplier_id: string
  name: string
  unit_of_measure: string
  market_price_cents: string
  discount_percent: string
  stock_quantity: string
  min_stock_quantity: string
  status: string
}

export type ProductPayload = {
  unit_id: string
  category_id: string
  supplier_id?: string
  name: string
  unit_of_measure: string
  market_price_cents: number
  discount_percent: number
  stock_quantity: number
  min_stock_quantity: number
  status: string
}

export function productFormInitialValues(): ProductFormValues {
  return {
    unit_id: '',
    category_id: '',
    supplier_id: '',
    name: '',
    unit_of_measure: '',
    market_price_cents: '',
    discount_percent: '',
    stock_quantity: '0',
    min_stock_quantity: '0',
    // Matches the database default (ProductStatus::Active).
    status: 'Active',
  }
}

function nonEmpty(message: string) {
  return v.check((value: string) => value.trim().length > 0, message)
}

function integerAtLeast(minimum: number, message: string) {
  return v.check((value: string) => {
    const parsed = Number(value)
    return Number.isInteger(parsed) && parsed >= minimum
  }, message)
}

function integerBetween(minimum: number, maximum: number, message: string) {
  return v.check((value: string) => {
    const parsed = Number(value)
    return Number.isInteger(parsed) && parsed >= minimum && parsed <= maximum
  }, message)
}

export function buildProductFormSchema(t: Translate) {
  return v.object({
    unit_id: v.pipe(v.string(), nonEmpty(t('admin.products.form.validation.unit_id_required'))),
    category_id: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.category_id_required')),
    ),
    // Optional: the backend takes it as Option and links suppliers with
    // ON DELETE SET NULL, so a product may exist without one.
    supplier_id: v.string(),
    name: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.name_required')),
      v.maxLength(255, t('admin.products.form.validation.name_max')),
    ),
    unit_of_measure: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.unit_of_measure_required')),
    ),
    // The column CHECK is `market_price_cents > 0`, and prices are whole cents.
    market_price_cents: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.market_price_required')),
      integerAtLeast(1, t('admin.products.form.validation.market_price_range')),
    ),
    discount_percent: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.discount_required')),
      integerBetween(
        DISCOUNT_MIN_PERCENT,
        DISCOUNT_MAX_PERCENT,
        t('admin.products.form.validation.discount_range'),
      ),
    ),
    // Empty means "let the column default apply"; the payload sends 0 anyway.
    stock_quantity: v.pipe(
      v.string(),
      integerAtLeast(0, t('admin.products.form.validation.non_negative')),
    ),
    min_stock_quantity: v.pipe(
      v.string(),
      integerAtLeast(0, t('admin.products.form.validation.non_negative')),
    ),
    status: v.pipe(v.string(), nonEmpty(t('admin.products.form.validation.status_required'))),
  })
}

/**
 * Builds the exact body `NewProduct` deserializes: numbers as numbers, the
 * optional supplier omitted when blank (never an empty string, which would
 * fail the UUID parse), and the name trimmed.
 */
export function buildProductPayload(values: ProductFormValues): ProductPayload {
  const payload: ProductPayload = {
    unit_id: values.unit_id,
    category_id: values.category_id,
    name: values.name.trim(),
    unit_of_measure: values.unit_of_measure,
    market_price_cents: Number(values.market_price_cents),
    discount_percent: Number(values.discount_percent),
    stock_quantity: values.stock_quantity === '' ? 0 : Number(values.stock_quantity),
    min_stock_quantity: values.min_stock_quantity === '' ? 0 : Number(values.min_stock_quantity),
    status: values.status,
  }
  if (values.supplier_id !== '') payload.supplier_id = values.supplier_id
  return payload
}

/**
 * Mirrors the generated column `market_price_cents - (market_price_cents *
 * discount_percent / 100)`, including PostgreSQL's integer truncation, so the
 * preview matches what the database will store.
 */
export function computeMemberPriceCents(
  marketPriceCents: unknown,
  discountPercent: unknown,
): number | null {
  const market = Number(marketPriceCents)
  const discount = Number(discountPercent)
  if (!Number.isInteger(market) || market <= 0) return null
  if (!Number.isInteger(discount) || discount < 0) return null
  return market - Math.trunc((market * discount) / 100)
}
