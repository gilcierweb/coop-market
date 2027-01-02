import * as v from 'valibot'

/** Translate function shape the schema builder needs; vue-i18n `t` fits. */
export type Translate = (key: string, named?: Record<string, unknown>) => string

// The manual movement types the admin endpoint accepts. Reservation types
// (OrderReserved/OrderReleased) are owned by the order lifecycle and the
// backend refuses them.
export const MANUAL_MOVEMENT_TYPES = [
  'PurchaseReceipt',
  'AdjustmentIn',
  'AdjustmentOut',
] as const

export const REFERENCE_NOTE_MAX_CHARS = 500

export type StockMovementFormValues = {
  product_id: string
  movement_type: string
  quantity: string
  reference_note: string
}

export type StockMovementPayload = {
  product_id: string
  movement_type: string
  quantity: number
  reference_note?: string
}

export function stockMovementFormInitialValues(): StockMovementFormValues {
  return {
    product_id: '',
    movement_type: '',
    quantity: '1',
    reference_note: '',
  }
}

function nonEmpty(message: string) {
  return v.check((value: string) => value.trim().length > 0, message)
}

function positiveInteger(message: string) {
  return v.check((value: string) => {
    const parsed = Number(value)
    return Number.isInteger(parsed) && parsed >= 1
  }, message)
}

export function buildStockMovementFormSchema(t: Translate) {
  return v.object({
    product_id: v.pipe(
      v.string(),
      nonEmpty(t('admin.stockMovements.form.validation.product_required')),
    ),
    movement_type: v.pipe(
      v.string(),
      nonEmpty(t('admin.stockMovements.form.validation.movement_type_required')),
      v.check(
        (value: string) =>
          (MANUAL_MOVEMENT_TYPES as readonly string[]).includes(value),
        t('admin.stockMovements.form.validation.movement_type_invalid'),
      ),
    ),
    quantity: v.pipe(
      v.string(),
      nonEmpty(t('admin.stockMovements.form.validation.quantity_required')),
      positiveInteger(t('admin.stockMovements.form.validation.quantity_positive')),
    ),
    reference_note: v.pipe(
      v.string(),
      v.maxLength(
        REFERENCE_NOTE_MAX_CHARS,
        t('admin.stockMovements.form.validation.note_max'),
      ),
    ),
  })
}

/**
 * Builds the exact body the manual stock-movement endpoint deserializes:
 * the quantity as a number and the optional note omitted when blank.
 */
export function buildStockMovementPayload(
  values: StockMovementFormValues,
): StockMovementPayload {
  const payload: StockMovementPayload = {
    product_id: values.product_id,
    movement_type: values.movement_type,
    quantity: Number(values.quantity),
  }
  if (values.reference_note.trim() !== '') {
    payload.reference_note = values.reference_note.trim()
  }
  return payload
}