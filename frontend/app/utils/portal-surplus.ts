/**
 * Pure math for the surplus simulator: the member types a hypothetical
 * surplus total and sees what their share of the cooperative's purchase
 * volume this period would earn. The real distribution runs on the backend
 * with integer cents and largest-remainder rounding, so these estimates may
 * differ from the payout by a few cents.
 */

/**
 * Parses a typed amount into cents. Accepts the pt-BR forms ("150,50",
 * "1.234,56", "R$ 150,50") and the dot-decimal form ("150.50"); a lone dot
 * is read as a decimal mark, not a thousands separator. Negative and
 * malformed input are refused instead of guessed.
 */
export function parseAmountToCents(raw: string): number | null {
  if (raw.includes('-')) return null
  const normalized = raw.replace(/[^\d.,]/g, '')
  if (!normalized) return null
  const withDotDecimal = normalized.includes(',')
    ? normalized.replaceAll('.', '').replaceAll(',', '.')
    : normalized
  if (!/^\d+(\.\d+)?$/.test(withDotDecimal)) return null
  const value = Number(withDotDecimal)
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