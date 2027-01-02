import { describe, expect, it } from 'vitest'
import * as v from 'valibot'

import {
  buildCategoryFormSchema,
  buildCategoryPayload,
  categoryToFormValues,
  slugify,
} from '../../../app/utils/category-form'
import type { CategoryFormValues } from '../../../app/utils/category-form'

const translate = (key: string) => `key:${key}`

function validValues(overrides: Partial<CategoryFormValues> = {}): CategoryFormValues {
  return { name: 'Graos e Cereais', slug: 'graos-e-cereais', ...overrides }
}

describe('slugify', () => {
  it('lowercases and joins words with hyphens', () => {
    expect(slugify('Graos e Cereais')).toBe('graos-e-cereais')
  })

  it('strips accents via decomposition', () => {
    expect(slugify('Bebidas Naturais')).toBe('bebidas-naturais')
    expect(slugify('Café Especial')).toBe('cafe-especial')
    expect(slugify('Açúcar')).toBe('acucar')
  })

  it('collapses symbols and keeps digits', () => {
    expect(slugify('Feijão! Tipo 1 (novo)')).toBe('feijao-tipo-1-novo')
    expect(slugify('  múltiplos   espaços  ')).toBe('multiplos-espacos')
  })

  it('preserves an existing hyphenated slug', () => {
    expect(slugify('graos-e-cereais')).toBe('graos-e-cereais')
  })
})

describe('buildCategoryFormSchema', () => {
  it('accepts a valid category', () => {
    const result = v.safeParse(buildCategoryFormSchema(translate), validValues())
    expect(result.success).toBe(true)
  })

  it('rejects a blank or overlong name', () => {
    expect(
      v.safeParse(buildCategoryFormSchema(translate), validValues({ name: '   ' })).success,
    ).toBe(false)
    expect(
      v.safeParse(
        buildCategoryFormSchema(translate),
        validValues({ name: 'a'.repeat(256) }),
      ).success,
    ).toBe(false)
  })

  it('rejects malformed slugs', () => {
    for (const slug of ['', 'Uppercase', 'trailing-', 'double--x', 'espaço', 'a b', 'under_score']) {
      const result = v.safeParse(buildCategoryFormSchema(translate), validValues({ slug }))
      expect(result.success, slug).toBe(false)
    }
  })

  it('accepts digit and hyphen slugs', () => {
    expect(
      v.safeParse(buildCategoryFormSchema(translate), validValues({ slug: 'nivel-2' })).success,
    ).toBe(true)
  })
})

describe('buildCategoryPayload', () => {
  it('trims the name and lowercases the slug', () => {
    expect(buildCategoryPayload({ name: '  Bebidas  ', slug: '  BEBIDAS ' })).toEqual({
      name: 'Bebidas',
      slug: 'bebidas',
    })
  })
})

describe('categoryToFormValues', () => {
  it('maps the persisted fields', () => {
    const values = categoryToFormValues({
      id: 'c1',
      name: 'Graos',
      slug: 'graos',
      created_at: '2027-01-01T00:00:00Z',
      updated_at: '2027-01-02T00:00:00Z',
    })
    expect(values).toEqual({ name: 'Graos', slug: 'graos' })
  })
})
