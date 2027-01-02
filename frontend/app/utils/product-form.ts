import * as v from 'valibot'
import type { Product } from '~/types/domain'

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

// The application enforces the discount range (the database no longer holds
// value rules); the form mirrors it so the rejection happens before the
// request, with a readable message instead of a server error.
export const DISCOUNT_MIN_PERCENT = 0
export const DISCOUNT_MAX_PERCENT = 50

// Mirrors the backend catalog limits (backend/src/models/product.rs).
export const DESCRIPTION_MAX_CHARS = 2000
export const BRAND_MAX_CHARS = 255
export const BARCODE_MIN_DIGITS = 12
export const BARCODE_MAX_DIGITS = 14

export type ProductFormValues = {
  unit_id: string
  category_id: string
  supplier_id: string
  name: string
  description: string
  unit_of_measure: string
  market_price_cents: string
  cost_price_cents: string
  discount_percent: string
  barcode: string
  brand: string
  expires_on: string
  stock_quantity: string
  min_stock_quantity: string
  status: string
}

export type ProductPayload = {
  unit_id: string
  category_id: string
  supplier_id?: string
  name: string
  description?: string
  unit_of_measure: string
  market_price_cents: number
  cost_price_cents?: number
  discount_percent: number
  barcode?: string
  brand?: string
  expires_on?: string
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
    description: '',
    unit_of_measure: '',
    market_price_cents: '',
    cost_price_cents: '',
    discount_percent: '',
    barcode: '',
    brand: '',
    expires_on: '',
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

// Blank means "not set": the optional numeric fields accept '' and only
// enforce the bound when a number is actually typed.
function optionalIntegerAtLeast(minimum: number, message: string) {
  return v.check((value: string) => {
    if (value.trim() === '') return true
    const parsed = Number(value)
    return Number.isInteger(parsed) && parsed >= minimum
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
    description: v.pipe(
      v.string(),
      v.maxLength(DESCRIPTION_MAX_CHARS, t('admin.products.form.validation.description_too_long')),
    ),
    unit_of_measure: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.unit_of_measure_required')),
    ),
    // Prices are positive whole cents; the backend enforces the same rules.
    market_price_cents: v.pipe(
      v.string(),
      nonEmpty(t('admin.products.form.validation.market_price_required')),
      integerAtLeast(1, t('admin.products.form.validation.market_price_range')),
    ),
    cost_price_cents: v.pipe(
      v.string(),
      optionalIntegerAtLeast(1, t('admin.products.form.validation.cost_positive')),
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
    // EAN-13, UPC-A and EAN-14 are 12 to 14 digits; blank means no barcode.
    barcode: v.pipe(
      v.string(),
      v.check(
        (value: string) =>
          value === '' ||
          new RegExp(`^[0-9]{${BARCODE_MIN_DIGITS},${BARCODE_MAX_DIGITS}}$`).test(value),
        t('admin.products.form.validation.barcode_invalid'),
      ),
    ),
    brand: v.pipe(
      v.string(),
      v.maxLength(BRAND_MAX_CHARS, t('admin.products.form.validation.brand_too_long')),
    ),
    // The date input emits YYYY-MM-DD; anything else cannot reach the server.
    expires_on: v.pipe(
      v.string(),
      v.check(
        (value: string) => value === '' || /^\d{4}-\d{2}-\d{2}$/.test(value),
        t('admin.products.form.validation.expires_on_invalid'),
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
    ...buildEditableProductFields(values),
    stock_quantity: values.stock_quantity === '' ? 0 : Number(values.stock_quantity),
  }
  return payload
}

/** The full-form update body is the create body without the stock balance. */
export type ProductUpdatePayload = Omit<ProductPayload, 'stock_quantity'>

export function buildProductUpdatePayload(values: ProductFormValues): ProductUpdatePayload {
  return buildEditableProductFields(values)
}

// Every field create and update share, including the optional columns. The
// backend takes those as Option: blank ones are omitted instead of sent as
// empty strings, which would fail their parsing.
function buildEditableProductFields(values: ProductFormValues): ProductUpdatePayload {
  const payload: ProductUpdatePayload = {
    unit_id: values.unit_id,
    category_id: values.category_id,
    name: values.name.trim(),
    unit_of_measure: values.unit_of_measure,
    market_price_cents: Number(values.market_price_cents),
    discount_percent: Number(values.discount_percent),
    min_stock_quantity: values.min_stock_quantity === '' ? 0 : Number(values.min_stock_quantity),
    status: values.status,
  }
  if (values.supplier_id !== '') payload.supplier_id = values.supplier_id
  if (values.description !== '') payload.description = values.description
  if (values.barcode !== '') payload.barcode = values.barcode
  if (values.brand !== '') payload.brand = values.brand
  if (values.expires_on !== '') payload.expires_on = values.expires_on
  if (values.cost_price_cents !== '') payload.cost_price_cents = Number(values.cost_price_cents)
  return payload
}

/** Maps a persisted product into the form's all-string inputs. */
export function productToFormValues(product: Product): ProductFormValues {
  return {
    unit_id: product.unit_id,
    category_id: product.category_id,
    supplier_id: product.supplier_id ?? '',
    name: product.name,
    description: product.description ?? '',
    unit_of_measure: product.unit_of_measure,
    market_price_cents: String(product.market_price_cents),
    cost_price_cents: product.cost_price_cents === null ? '' : String(product.cost_price_cents),
    discount_percent: String(product.discount_percent),
    barcode: product.barcode ?? '',
    brand: product.brand ?? '',
    expires_on: product.expires_on ?? '',
    stock_quantity: String(product.stock_quantity),
    min_stock_quantity: String(product.min_stock_quantity),
    status: product.status,
  }
}

/**
 * Mirrors `Product::member_price_cents()` on the backend (market price minus
 * the member discount, integer division truncating toward zero), so the
 * preview matches the price the order service will snapshot.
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
