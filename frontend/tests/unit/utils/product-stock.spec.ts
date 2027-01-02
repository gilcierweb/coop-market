import { describe, expect, it } from 'vitest'

import { isBelowMinimum } from '../../../app/utils/product-stock'

describe('isBelowMinimum', () => {
  it('is true only when stock is strictly below the minimum', () => {
    expect(isBelowMinimum(0, 5)).toBe(true)
    expect(isBelowMinimum(4, 5)).toBe(true)
    // Exactly at the threshold is sufficient, matching the backend query.
    expect(isBelowMinimum(5, 5)).toBe(false)
    expect(isBelowMinimum(10, 5)).toBe(false)
  })

  it('treats a zero minimum as no threshold', () => {
    expect(isBelowMinimum(0, 0)).toBe(false)
    expect(isBelowMinimum(-1, 0)).toBe(true)
  })
})