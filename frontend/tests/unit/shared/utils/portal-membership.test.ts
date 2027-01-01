import { describe, expect, it } from 'vitest'

import { validateMembershipApplication } from '~/utils/portal-membership'

const valid = { unitId: 'unit-1', fullName: 'Maria Cooperada', phone: '+55 85 90000-0000' }

describe('validateMembershipApplication', () => {
  it('accepts a complete application', () => {
    expect(validateMembershipApplication(valid)).toEqual({})
  })

  it('requires a unit', () => {
    expect(validateMembershipApplication({ ...valid, unitId: '' })).toEqual({
      unitId: 'required',
    })
  })

  it('requires a full name with a real value, not whitespace', () => {
    expect(validateMembershipApplication({ ...valid, fullName: '   ' })).toEqual({
      fullName: 'required',
    })
  })

  it('refuses a full name longer than the column allows', () => {
    const errors = validateMembershipApplication({
      ...valid,
      fullName: `  ${'x'.repeat(121)}  `,
    })
    expect(errors).toEqual({ fullName: 'too_long' })
  })

  it('refuses a phone longer than the column allows', () => {
    expect(validateMembershipApplication({ ...valid, phone: 'p'.repeat(31) })).toEqual({
      phone: 'too_long',
    })
  })

  it('collects every invalid field at once', () => {
    expect(
      validateMembershipApplication({ unitId: '', fullName: '', phone: 'p'.repeat(31) }),
    ).toEqual({ unitId: 'required', fullName: 'required', phone: 'too_long' })
  })
})