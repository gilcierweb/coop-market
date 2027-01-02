import { describe, expect, it } from 'vitest'

import { buildStatusDonut } from '~/utils/dashboard-charts'

function translate(key: string): string {
  return `translated:${key}`
}

function labelKey(status: string): string {
  return `labels.${status}`
}

describe('buildStatusDonut', () => {
  it('translates every row label and mirrors it in the legend', () => {
    const donut = buildStatusDonut(
      [
        { status: 'Open', count: 2 },
        { status: 'Cancelled', count: 1 },
      ],
      labelKey,
      translate,
    )

    expect(donut.data).toEqual([
      { label: 'translated:labels.Open', value: 2 },
      { label: 'translated:labels.Cancelled', value: 1 },
    ])
    expect(donut.categories).toEqual({
      'translated:labels.Open': { name: 'translated:labels.Open' },
      'translated:labels.Cancelled': { name: 'translated:labels.Cancelled' },
    })
  })

  it('produces empty rows and legend for an empty distribution', () => {
    const donut = buildStatusDonut([], labelKey, translate)
    expect(donut.data).toEqual([])
    expect(donut.categories).toEqual({})
  })
})
