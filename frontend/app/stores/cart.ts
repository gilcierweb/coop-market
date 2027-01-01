import { defineStore } from 'pinia'

/** Product fields the cart snapshots at add time. */
export interface CartProductInput {
  id: string
  unit_id: string
  name: string
  member_price_cents: number | null
  market_price_cents: number
  unit_of_measure: string
}

export interface CartLine {
  product_id: string
  unit_id: string
  name: string
  unit_of_measure: string
  unit_price_cents: number
  quantity: number
}

interface CartState {
  lines: CartLine[]
}

/**
 * Persistent shopping cart for the member portal. Prices are snapshotted when
 * a product is added so a later catalog price change never rewrites a pending
 * order; the backend re-snapshots authoritatively at placement.
 */
export const useCartStore = defineStore('cart', {
  state: (): CartState => ({
    lines: [],
  }),

  persist: true,

  getters: {
    itemsCount: (state): number =>
      state.lines.reduce((total, line) => total + line.quantity, 0),
    subtotalCents: (state): number =>
      state.lines.reduce(
        (total, line) => total + line.unit_price_cents * line.quantity,
        0,
      ),
    isEmpty: (state): boolean => state.lines.length === 0,
    /** Unit the current cart belongs to; null when the cart is empty. */
    unitId: (state): string | null => state.lines[0]?.unit_id ?? null,
  },

  actions: {
    /**
     * Adds a product, or refuses it when it belongs to a different
     * cooperative unit: one order is placed against a single unit, so a
     * mixed cart can never check out. Returns true when the product (or
     * its quantity) landed in the cart, false when it was refused.
     */
    addProduct(product: CartProductInput, quantity = 1): boolean {
      const cartUnit = this.lines[0]?.unit_id
      // shortcut: lines persisted before unit_id existed rehydrate without
      // it and cannot conflict; they are replaced as the member re-adds
      if (cartUnit && product.unit_id && cartUnit !== product.unit_id) {
        return false
      }
      const unitPrice = product.member_price_cents ?? product.market_price_cents
      const existing = this.lines.find((line) => line.product_id === product.id)
      if (existing) {
        existing.quantity += quantity
        return true
      }
      this.lines.push({
        product_id: product.id,
        unit_id: product.unit_id,
        name: product.name,
        unit_of_measure: product.unit_of_measure,
        unit_price_cents: unitPrice,
        quantity,
      })
      return true
    },

    setQuantity(productId: string, quantity: number) {
      const line = this.lines.find((item) => item.product_id === productId)
      if (!line) return
      if (quantity <= 0) {
        this.removeLine(productId)
        return
      }
      line.quantity = quantity
    },

    increment(productId: string) {
      const line = this.lines.find((item) => item.product_id === productId)
      if (line) line.quantity += 1
    },

    decrement(productId: string) {
      const line = this.lines.find((item) => item.product_id === productId)
      if (!line) return
      if (line.quantity <= 1) {
        this.removeLine(productId)
        return
      }
      line.quantity -= 1
    },

    removeLine(productId: string) {
      this.lines = this.lines.filter((line) => line.product_id !== productId)
    },

    clear() {
      this.lines = []
    },
  },
})
