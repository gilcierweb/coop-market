/**
 * Pure math for the surplus simulator: the member types a hypothetical
 * surplus total and sees what their share of the cooperative's purchase
 * volume this period would earn. The real distribution runs on the backend
 * with integer cents and largest-remainder rounding, so these estimates may
 * differ from the payout by a few cents.
 */

/**
 * Parses a typed amount into cents. The last occurring separator is the
 * decimal mark, so both the pt-BR forms ("150,50", "1.234,56", "R$ 150,50")
 * and the en-US forms ("150.50", "1,234.56") parse correctly. A lone
 * separator group with no other cue is read as a decimal ("1,234" is 123
 * cents, not 123400). Negative and malformed input are refused instead of
 * guessed.
 */
export function parseAmountToCents(raw: string): number | null {
  if (raw.includes('-')) return null
  const normalized = raw.replace(/[^\d.,]/g, '')
  if (!normalized) return null

  const lastComma = normalized.lastIndexOf(',')
  const lastDot = normalized.lastIndexOf('.')
  let cleaned = normalized
  if (lastComma !== -1 && lastDot !== -1) {
    if (lastComma > lastDot) {
      cleaned = normalized.replaceAll('.', '').replaceAll(',', '.')
    } else {
      cleaned = normalized.replaceAll(',', '')
    }
  } else if (lastComma !== -1) {
    cleaned = normalized.replaceAll(',', '.')
  }

  if (!/^\d+(\.\d+)?$/.test(cleaned)) return null
  const value = Number(cleaned)
  if (!Number.isFinite(value)) return null
  return Math.round(value * 100)
}

/**
 * The member's percentage share of the cooperative purchase volume. Null
 * when the cooperative moved no volume in the period, because a share of
 * nothing is undefined.
 */
export function memberSharePercent(
  memberVolumeCents: number,
  unitTotalVolumeCents: number,
): number | null {
  if (unitTotalVolumeCents <= 0) return null
  return (memberVolumeCents / unitTotalVolumeCents) * 100
}

/**
 * Estimated cents for a hypothetical surplus total, proportional to the
 * member's volume share. Null when the estimate is undefined (no cooperative
 * volume in the period) or the typed total is invalid.
 */
export function estimateSurplusCents(
  hypotheticalTotalCents: number,
  memberVolumeCents: number,
  unitTotalVolumeCents: number,
): number | null {
  if (unitTotalVolumeCents <= 0) return null
  if (!Number.isFinite(hypotheticalTotalCents) || hypotheticalTotalCents < 0) return null
  return Math.round((hypotheticalTotalCents * memberVolumeCents) / unitTotalVolumeCents)
}
