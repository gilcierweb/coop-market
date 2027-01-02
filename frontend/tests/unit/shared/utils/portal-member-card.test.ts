import { describe, expect, it } from 'vitest'

import { memberStatusLabelKey } from '~/utils/portal-member-card'

describe('memberStatusLabelKey', () => {
  it('maps every member status to a namespaced i18n key', () => {
    expect(memberStatusLabelKey('Pending')).toBe('portal.memberCard.status.Pending')
    expect(memberStatusLabelKey('Active')).toBe('portal.memberCard.status.Active')
    expect(memberStatusLabelKey('Delinquent')).toBe('portal.memberCard.status.Delinquent')
    expect(memberStatusLabelKey('Suspended')).toBe('portal.memberCard.status.Suspended')
    expect(memberStatusLabelKey('Terminated')).toBe('portal.memberCard.status.Terminated')
  })

  it('falls back to the unknown label for a status the frontend does not know yet', () => {
    expect(memberStatusLabelKey('FutureStatus')).toBe('portal.memberCard.status.Unknown')
  })
})
