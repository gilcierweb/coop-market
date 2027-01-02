import { describe, expect, it } from 'vitest'

import {
  estimateSurplusCents,
  memberSharePercent,
  parseAmountToCents,
} from '~/utils/portal-surplus'

describe('parseAmountToCents', () => {
  it('parses the pt-BR comma decimal form', () => {
    expect(parseAmountToCents('150,50')).toBe(15050)
    expect(parseAmountToCents('0,05')).toBe(5)
    expect(parseAmountToCents('0')).toBe(0)
    expect(parseAmountToCents('0,00')).toBe(0)
  })

  it('parses thousands separators and the currency symbol', () => {
    expect(parseAmountToCents('1.234,56')).toBe(123456)
    expect(parseAmountToCents('R$ 1.234,56')).toBe(123456)
    expect(parseAmountToCents(' 12,3 ')).toBe(1230)
  })

  it('parses the dot decimal form', () => {
    expect(parseAmountToCents('150.50')).toBe(15050)
  })

  it('reads the last separator as the decimal mark for en-US thousands', () => {
    expect(parseAmountToCents('1,234.56')).toBe(123456)
    expect(parseAmountToCents('12,345.67')).toBe(1234567)
  })

  it('refuses empty, negative and malformed input', () => {
    expect(parseAmountToCents('')).toBeNull()
    expect(parseAmountToCents('   ')).toBeNull()
    expect(parseAmountToCents('abc')).toBeNull()
    expect(parseAmountToCents('-5,00')).toBeNull()
    expect(parseAmountToCents('1,234,567')).toBeNull()
    expect(parseAmountToCents('1.2.3')).toBeNull()
  })
})

describe('memberSharePercent', () => {
  it('reports the volume share as a percentage', () => {
    expect(memberSharePercent(50_000, 200_000)).toBe(25)
    expect(memberSharePercent(0, 200_000)).toBe(0)
  })

  it('is undefined when the cooperative moved no volume', () => {
    expect(memberSharePercent(50_000, 0)).toBeNull()
  })
})

describe('estimateSurplusCents', () => {
  it('estimates proportionally to the member volume share', () => {
    // 25% of the cooperative volume earns 25% of a R$ 100,00 surplus.
    expect(estimateSurplusCents(10_000, 50_000, 200_000)).toBe(2_500)
    expect(estimateSurplusCents(10_000, 0, 200_000)).toBe(0)
  })

  it('rounds to the nearest cent', () => {
    // 100 cents over 3 members: one cent of remainder goes somewhere.
    expect(estimateSurplusCents(100, 1, 3)).toBe(33)
    expect(estimateSurplusCents(101, 1, 3)).toBe(34)
  })

  it('is undefined without cooperative volume or with an invalid total', () => {
    expect(estimateSurplusCents(10_000, 50_000, 0)).toBeNull()
    expect(estimateSurplusCents(-1, 50_000, 200_000)).toBeNull()
    expect(estimateSurplusCents(Number.NaN, 50_000, 200_000)).toBeNull()
  })
})