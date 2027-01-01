export type MembershipApplicationInput = {
  unitId: string
  fullName: string
  phone: string
}

export type MembershipApplicationErrors = Partial<
  Record<'unitId' | 'fullName' | 'phone', 'required' | 'too_long'>
>

// The limits mirror the membership_requests columns (full_name VARCHAR(120),
// phone VARCHAR(30)); the backend re-validates and remains the source of truth.
const FULL_NAME_MAX = 120
const PHONE_MAX = 30

export function validateMembershipApplication(
  input: MembershipApplicationInput,
): MembershipApplicationErrors {
  const errors: MembershipApplicationErrors = {}

  if (!input.unitId) errors.unitId = 'required'

  const fullName = input.fullName.trim()
  if (!fullName) errors.fullName = 'required'
  else if (fullName.length > FULL_NAME_MAX) errors.fullName = 'too_long'

  if (input.phone.length > PHONE_MAX) errors.phone = 'too_long'

  return errors
}