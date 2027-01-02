import * as v from 'valibot'
import type { Translate } from '~/utils/form-types'
import { hasNumericValue, isIntegerAtLeast } from '~/utils/form-numeric'

// The manual movement types the admin endpoint accepts. Reservation types
// (OrderReserved/OrderReleased) are owned by the order lifecycle and the
// backend refuses them.
export const MANUAL_MOVEMENT_TYPES = [
  'PurchaseReceipt',
  'AdjustmentIn',
  'AdjustmentOut',
] as const

export const REFERENCE_NOTE_MAX_CHARS = 500

// Every wire variant gets a label key; the form select iterates only the
// three manual types, while the movement history list renders all five.
export const MOVEMENT_TYPE_LABEL_KEYS: Record<string, string> = {
  PurchaseReceipt: 'admin.stockMovements.form.fields.movementType.options.PurchaseReceipt',
  OrderReserved: 'admin.stockMovements.form.fields.movementType.options.OrderReserved',
  OrderReleased: 'admin.stockMovements.form.fields.movementType.options.OrderReleased',
  AdjustmentIn: 'admin.stockMovements.form.fields.movementType.options.AdjustmentIn',
  AdjustmentOut: 'admin.stockMovements.form.fields.movementType.options.AdjustmentOut',
}

/** i18n key for a movement type, or the raw value when it is unknown. */
export function movementTypeLabelKey(type: unknown): string {
  const raw = String(type ?? '')
  return MOVEMENT_TYPE_LABEL_KEYS[raw] ?? raw
}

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
    // Vue casts type="number" inputs to number after the first keystroke;
    // the shared predicates accept the string|number union.
    quantity: v.pipe(
      v.unknown(),
      v.check(hasNumericValue, t('admin.stockMovements.form.validation.quantity_required')),
      v.check(
        (value) => isIntegerAtLeast(value, 1),
        t('admin.stockMovements.form.validation.quantity_positive'),
      ),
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
