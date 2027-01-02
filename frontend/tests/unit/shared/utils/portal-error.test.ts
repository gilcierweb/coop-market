import { describe, expect, it } from 'vitest'

import {
  apiErrorStatus,
  isBackendUnavailableError,
  isMembershipRequiredError,
} from '~/utils/portal-error'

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

describe('isBackendUnavailableError', () => {
  it('is true for the proxy 503 and its error code', () => {
    expect(isBackendUnavailableError({ statusCode: 503 })).toBe(true)
    expect(isBackendUnavailableError({ status: 503 })).toBe(true)
    expect(
      isBackendUnavailableError({ data: { error: { code: 'BACKEND_UNAVAILABLE' } } }),
    ).toBe(true)
  })

  it('is true for the proxy 502 unreachable shape', () => {
    expect(
      isBackendUnavailableError({
        statusCode: 502,
        data: { reason: 'BACKEND_UNAVAILABLE' },
      }),
    ).toBe(true)
  })

  it('is false for domain errors and plain failures', () => {
    expect(isBackendUnavailableError({ statusCode: 422 })).toBe(false)
    expect(isBackendUnavailableError({ statusCode: 403 })).toBe(false)
    expect(isBackendUnavailableError(new Error('boom'))).toBe(false)
  })
})
