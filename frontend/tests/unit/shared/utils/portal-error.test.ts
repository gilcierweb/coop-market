import { describe, expect, it } from 'vitest'

import { apiErrorStatus, isMembershipRequiredError } from '~/utils/portal-error'

describe('apiErrorStatus', () => {
  it('reads the status from an ofetch FetchError shape', () => {
    expect(apiErrorStatus({ statusCode: 403 })).toBe(403)
    expect(apiErrorStatus({ status: 404 })).toBe(404)
    expect(apiErrorStatus({ response: { status: 409 } })).toBe(409)
  })

  it('returns null for values without an HTTP status', () => {
    expect(apiErrorStatus(new Error('network down'))).toBeNull()
    expect(apiErrorStatus(null)).toBeNull()
    expect(apiErrorStatus(undefined)).toBeNull()
  })
})

describe('isMembershipRequiredError', () => {
  it('is true only for 403 on the member-only portal endpoints', () => {
    expect(isMembershipRequiredError({ statusCode: 403 })).toBe(true)
    expect(isMembershipRequiredError({ status: 403 })).toBe(true)
    expect(isMembershipRequiredError({ statusCode: 401 })).toBe(false)
    expect(isMembershipRequiredError({ statusCode: 400 })).toBe(false)
    expect(isMembershipRequiredError(new Error('boom'))).toBe(false)
  })
})
