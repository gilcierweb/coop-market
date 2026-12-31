import { describe, expect, it } from 'vitest'

import { buildCatalogQuery, unitLabelKey } from '~/utils/catalog'
import type { UnitOfMeasure } from '~/types/domain'

describe('buildCatalogQuery', () => {
  it('maps filters to the snake_case API keys', () => {
    const query = buildCatalogQuery({
      unitId: 'unit-1',
      categoryId: 'category-2',
      search: 'Arroz',
      page: 2,
      perPage: 12,
    })

    expect(query).toEqual({
      unit_id: 'unit-1',
      category_id: 'category-2',
      search: 'Arroz',
      page: 2,
      per_page: 12,
    })
  })

  it('drops empty filters so the URL carries no blank parameters', () => {
    const query = buildCatalogQuery({
      unitId: null,
      categoryId: undefined,
      search: '   ',
      page: 1,
      perPage: 12,
    })

    expect(query).toEqual({ page: 1, per_page: 12 })
    expect('unit_id' in query).toBe(false)
    expect('category_id' in query).toBe(false)
    expect('search' in query).toBe(false)
  })

  it('trims the search term', () => {
    const query = buildCatalogQuery({ search: '  feijao  ' })
    expect(query.search).toBe('feijao')
  })
})

describe('unitLabelKey', () => {
  it('maps every backend unit discriminant to an i18n key', () => {
    const units: UnitOfMeasure[] = [
      'Kg',
      'G',
      'Literal',
      'Milliliter',
      'Unit',
      'Pack',
      'Dozen',
      'Box',
    ]

    for (const unit of units) {
      expect(unitLabelKey(unit)).toBe(`portal.catalog.units.${unit}`)
    }
  })

  it('falls back to the unit label for an unknown discriminant', () => {
    expect(unitLabelKey('Unknown' as UnitOfMeasure)).toBe('portal.catalog.units.Unit')
  })
})
