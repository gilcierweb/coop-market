import type {
  CreatePortalOrderPayload,
  OrderPaymentMethod,
  OrderStatus,
  PortalPaymentMethodInput,
} from '~/types/domain'

/**
 * Builds the checkout request from cart lines. Only product id and quantity
 * leave the browser: the backend re-resolves price, stock, unit, status and
 * credit, so the names and snapshot prices kept in the persisted cart can
 * never influence the order total.
 */
export function buildOrderPayload(
  lines: ReadonlyArray<{ product_id: string; quantity: number }>,
  paymentMethod: PortalPaymentMethodInput,
): CreatePortalOrderPayload {
  return {
    payment_method: paymentMethod,
    items: lines.map((line) => ({
      product_id: line.product_id,
      quantity: line.quantity,
    })),
  }
}

/**
 * Order statuses serialize as their Rust variant names. The dictionary lives
 * in the portal locale files under portal.orders.status.*.
 */
export const ORDER_STATUS_LABEL_KEYS: Record<OrderStatus, string> = {
  Open: 'portal.orders.status.Open',
  Confirmed: 'portal.orders.status.Confirmed',
  PickedUp: 'portal.orders.status.PickedUp',
  Cancelled: 'portal.orders.status.Cancelled',
}

export function orderStatusLabelKey(status: OrderStatus | string): string {
  return (
    ORDER_STATUS_LABEL_KEYS[status as OrderStatus] ?? 'portal.orders.status.Unknown'
  )
}

/** Badge tone per status; full class literals so Tailwind detects them. */
export const ORDER_STATUS_BADGE_CLASSES: Record<OrderStatus, string> = {
  Open: 'badge-warning badge-soft',
  Confirmed: 'badge-info badge-soft',
  PickedUp: 'badge-success badge-soft',
  Cancelled: 'badge-error badge-soft',
}

export function orderStatusBadgeClass(status: OrderStatus | string): string {
  return ORDER_STATUS_BADGE_CLASSES[status as OrderStatus] ?? 'badge-ghost'
}

/** Payment methods on the Order response serialize as Rust variant names. */
export const ORDER_PAYMENT_LABEL_KEYS: Record<OrderPaymentMethod, string> = {
  Upfront: 'portal.orders.payment.Upfront',
  MutualCredit: 'portal.orders.payment.MutualCredit',
  Pix: 'portal.orders.payment.Pix',
}

export function paymentMethodLabelKey(method: OrderPaymentMethod | string): string {
  return (
    ORDER_PAYMENT_LABEL_KEYS[method as OrderPaymentMethod]
    ?? 'portal.orders.payment.Unknown'
  )
}
