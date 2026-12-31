import type { UnitOfMeasure } from '~/types/domain'

/** Filters and pagination the portal catalog sends to the public API. */
export interface CatalogFilters {
  unitId?: string | null
  categoryId?: string | null
  search?: string | null
  page?: number
  perPage?: number
}

export type CatalogQueryValue = string | number

/**
 * Builds the snake_case query object the catalog endpoints expect. Empty
 * filters are dropped so the URL never carries blank `search=` or `unit_id=`
 * parameters, and the search term is trimmed.
 */
export function buildCatalogQuery(
  filters: CatalogFilters,
): Record<string, CatalogQueryValue> {
  const query: Record<string, CatalogQueryValue> = {}

  if (filters.unitId) query.unit_id = filters.unitId
  if (filters.categoryId) query.category_id = filters.categoryId

  const search = filters.search?.trim()
  if (search) query.search = search

  if (filters.page !== undefined) query.page = filters.page
  if (filters.perPage !== undefined) query.per_page = filters.perPage

  return query
}

/** Maps each backend UnitOfMeasure discriminant to its i18n label key. */
export const UNIT_LABEL_KEYS: Record<UnitOfMeasure, string> = {
  Kg: 'portal.catalog.units.Kg',
  G: 'portal.catalog.units.G',
  Literal: 'portal.catalog.units.Literal',
  Milliliter: 'portal.catalog.units.Milliliter',
  Unit: 'portal.catalog.units.Unit',
  Pack: 'portal.catalog.units.Pack',
  Dozen: 'portal.catalog.units.Dozen',
  Box: 'portal.catalog.units.Box',
}

/** Returns the i18n key for a unit, falling back to the generic unit label. */
export function unitLabelKey(unit: UnitOfMeasure | string): string {
  return UNIT_LABEL_KEYS[unit as UnitOfMeasure] ?? UNIT_LABEL_KEYS.Unit
}
