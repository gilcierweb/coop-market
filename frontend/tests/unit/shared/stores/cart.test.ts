import { beforeEach, describe, expect, it, vi } from 'vitest'

// Store tests need the real reactive state and the real pinia.
vi.unmock('vue')
vi.unmock('pinia')

import { createPinia, setActivePinia } from 'pinia'
import { useCartStore, type CartProductInput } from '~/stores/cart'

const rice: CartProductInput = {
  id: 'prod-rice',
  unit_id: 'unit-a',
  name: 'Arroz 5kg',
  member_price_cents: 2400,
  market_price_cents: 3000,
  unit_of_measure: 'Pack',
}

const beans: CartProductInput = {
  id: 'prod-beans',
  unit_id: 'unit-a',
  name: 'Feijao 1kg',
  member_price_cents: null,
  market_price_cents: 900,
  unit_of_measure: 'Unit',
}

const otherUnit: CartProductInput = {
  id: 'prod-other',
  unit_id: 'unit-b',
  name: 'Cafe 500g',
  member_price_cents: 1800,
  market_price_cents: 2200,
  unit_of_measure: 'Pack',
}

beforeEach(() => {
  setActivePinia(createPinia())
})

describe('cart store', () => {
  it('adds a product with the cooperative price and accumulates quantity', () => {
    const cart = useCartStore()
    expect(cart.addProduct(rice)).toBe(true)
    expect(cart.addProduct(rice, 2)).toBe(true)

    expect(cart.lines).toHaveLength(1)
    expect(cart.lines[0].quantity).toBe(3)
    expect(cart.lines[0].unit_price_cents).toBe(2400)
    expect(cart.unitId).toBe('unit-a')
    expect(cart.itemsCount).toBe(3)
  })

  it('refuses a product from a different cooperative unit', () => {
    const cart = useCartStore()
    cart.addProduct(rice)

    const accepted = cart.addProduct(otherUnit)

    expect(accepted).toBe(false)
    expect(cart.lines).toHaveLength(1)
    expect(cart.lines[0].product_id).toBe(rice.id)
    expect(cart.unitId).toBe('unit-a')
  })

  it('falls back to market price when the member price is absent', () => {
    const cart = useCartStore()
    cart.addProduct(beans)
    expect(cart.lines[0].unit_price_cents).toBe(900)
  })

  it('computes the subtotal from snapshot prices', () => {
    const cart = useCartStore()
    cart.addProduct(rice, 2) // 2 * 2400
    cart.addProduct(beans, 1) // 900
    expect(cart.subtotalCents).toBe(5700)
  })

  it('changes quantity and removes a line when quantity reaches zero', () => {
    const cart = useCartStore()
    cart.addProduct(rice, 2)

    cart.decrement(rice.id)
    expect(cart.lines[0].quantity).toBe(1)

    cart.setQuantity(rice.id, 0)
    expect(cart.lines).toHaveLength(0)
  })

  it('removes a line and clears the cart', () => {
    const cart = useCartStore()
    cart.addProduct(rice)
    cart.addProduct(beans)

    cart.removeLine(rice.id)
    expect(cart.lines).toHaveLength(1)
    expect(cart.lines[0].product_id).toBe(beans.id)

    cart.clear()
    expect(cart.isEmpty).toBe(true)
    expect(cart.itemsCount).toBe(0)
  })
})
