import { describe, expect, it } from 'vitest'

import {
  buildOrderPayload,
  orderStatusBadgeClass,
  orderStatusLabelKey,
  paymentMethodLabelKey,
} from '~/utils/portal-order'

describe('buildOrderPayload', () => {
  it('sends only product id and quantity, dropping cart snapshot prices and names', () => {
    const payload = buildOrderPayload(
      [
        {
          product_id: 'prod-1',
          quantity: 2,
          name: 'Arroz',
          unit_price_cents: 2400,
        } as never,
        { product_id: 'prod-2', quantity: 1 },
      ],
      'mutual_credit',
    )

    expect(payload).toEqual({
      payment_method: 'mutual_credit',
      items: [
        { product_id: 'prod-1', quantity: 2 },
        { product_id: 'prod-2', quantity: 1 },
      ],
    })
    // The security contract: no price or label field reaches the order request.
    expect(Object.keys(payload.items[0]!).sort()).toEqual(['product_id', 'quantity'])
  })

  it('uses the lowercase wire discriminant for upfront orders', () => {
    const payload = buildOrderPayload([{ product_id: 'p', quantity: 1 }], 'upfront')
    expect(payload.payment_method).toBe('upfront')
  })

  it('accepts the Pix payment method discriminant', () => {
    const payload = buildOrderPayload([{ product_id: 'p', quantity: 1 }], 'pix')
    expect(payload.payment_method).toBe('pix')
  })
})

describe('order status presentation', () => {
  it('maps every backend variant to a namespaced i18n key', () => {
    expect(orderStatusLabelKey('Open')).toBe('portal.orders.status.Open')
    expect(orderStatusLabelKey('Confirmed')).toBe('portal.orders.status.Confirmed')
    expect(orderStatusLabelKey('PickedUp')).toBe('portal.orders.status.PickedUp')
    expect(orderStatusLabelKey('Cancelled')).toBe('portal.orders.status.Cancelled')
  })

  it('falls back to the unknown label for a status the frontend does not know yet', () => {
    expect(orderStatusLabelKey('FutureStatus')).toBe('portal.orders.status.Unknown')
  })

  it('gives each known status a badge tone and a neutral fallback', () => {
    expect(orderStatusBadgeClass('Open')).toContain('badge-warning')
    expect(orderStatusBadgeClass('PickedUp')).toContain('badge-success')
    expect(orderStatusBadgeClass('Cancelled')).toContain('badge-error')
    expect(orderStatusBadgeClass('FutureStatus')).toBe('badge-ghost')
  })
})

describe('payment method presentation', () => {
  it('maps the serialized variant names to i18n keys', () => {
    expect(paymentMethodLabelKey('Upfront')).toBe('portal.orders.payment.Upfront')
    expect(paymentMethodLabelKey('MutualCredit')).toBe(
      'portal.orders.payment.MutualCredit',
    )
    expect(paymentMethodLabelKey('Pix')).toBe('portal.orders.payment.Pix')
    expect(paymentMethodLabelKey('Whatever')).toBe('portal.orders.payment.Unknown')
  })
})
