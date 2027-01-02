import type { MemberStatus } from '~/types/domain'

/**
 * Member statuses serialize as their Rust variant names. The dictionary
 * lives in the portal locale files under portal.memberCard.status.*.
 */
export const MEMBER_STATUS_LABEL_KEYS: Record<MemberStatus, string> = {
  Pending: 'portal.memberCard.status.Pending',
  Active: 'portal.memberCard.status.Active',
  Delinquent: 'portal.memberCard.status.Delinquent',
  Suspended: 'portal.memberCard.status.Suspended',
  Terminated: 'portal.memberCard.status.Terminated',
}

export function memberStatusLabelKey(status: MemberStatus | string): string {
  return (
    MEMBER_STATUS_LABEL_KEYS[status as MemberStatus]
    ?? 'portal.memberCard.status.Unknown'
  )
}
