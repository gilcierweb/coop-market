type LabelKeyFn = (status: string) => string
type TranslateFn = (key: string) => string

export interface StatusDonutData {
  data: { label: string; value: number }[]
  categories: Record<string, { name: string }>
}

/**
 * Turns a status distribution into DonutChart-ready rows: translated labels
 * as segment names plus a matching legend entry per segment. Statuses the
 * label function does not know still appear under their raw name through the
 * unknown-label fallback.
 */
export function buildStatusDonut(
  rows: readonly { status: string; count: number }[],
  labelKey: LabelKeyFn,
  t: TranslateFn,
): StatusDonutData {
  const data = rows.map((row) => ({
    label: t(labelKey(row.status)),
    value: row.count,
  }))
  const categories = Object.fromEntries(
    data.map((row) => [row.label, { name: row.label }]),
  )
  return { data, categories }
}
