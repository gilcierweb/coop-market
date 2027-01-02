/**
 * Reads the HTTP status from the error shapes the portal handles: an ofetch
 * FetchError (`statusCode`/`response.status`) and the normalized error the
 * `useApi` wrapper throws (`statusCode`).
 */
export function apiErrorStatus(error: unknown): number | null {
  const candidate = error as {
    statusCode?: number
    status?: number
    response?: { status?: number }
  } | null

  if (typeof candidate?.statusCode === 'number') return candidate.statusCode
  if (typeof candidate?.status === 'number') return candidate.status
  if (typeof candidate?.response?.status === 'number') return candidate.response.status
  return null
}

/**
 * The portal order endpoints return 403 only when the authenticated user has
 * no cooperative member profile (`require_member`). A missing profile is an
 * onboarding state, not a transient failure, so the UI shows a dedicated
 * membership notice instead of a retryable error.
 */
export function isMembershipRequiredError(error: unknown): boolean {
  return apiErrorStatus(error) === 403
}

/**
 * The frontend proxy answers 503 (wakeup exhausted) or 502 (backend
 * unreachable) with a fixed English message when the backend is down. That
 * is infrastructure, not a domain error, so the UI shows its own localized
 * copy (common.backendUnavailable) instead of the raw one.
 */
export function isBackendUnavailableError(error: unknown): boolean {
  const candidate = error as {
    data?: { error?: { code?: string }; reason?: string }
  } | null
  return (
    apiErrorStatus(error) === 503
    || candidate?.data?.error?.code === 'BACKEND_UNAVAILABLE'
    || candidate?.data?.reason === 'BACKEND_UNAVAILABLE'
  )
}
