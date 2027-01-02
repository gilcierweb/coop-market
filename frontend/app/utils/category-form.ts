import * as v from 'valibot'
import type { Category } from '~/types/domain'

/** Translate function shape the schema builder needs; vue-i18n `t` fits. */
export type Translate = (key: string, named?: Record<string, unknown>) => string

export const CATEGORY_NAME_MAX_CHARS = 255
export const CATEGORY_SLUG_MAX_CHARS = 100
const SLUG_PATTERN = /^[a-z0-9]+(?:-[a-z0-9]+)*$/

export type CategoryFormValues = {
  name: string
  slug: string
}

export function categoryFormInitialValues(): CategoryFormValues {
  return { name: '', slug: '' }
}

/**
 * Rails-style parameterization for the slug field: accents are decomposed
 * and stripped, everything non-alphanumeric becomes a single hyphen.
 */
export function slugify(text: string): string {
  return text
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
}

export function buildCategoryFormSchema(t: Translate) {
  return v.object({
    name: v.pipe(
      v.string(),
      v.check((value: string) => value.trim().length > 0, t('admin.categories.form.validation.name_required')),
      v.maxLength(CATEGORY_NAME_MAX_CHARS, t('admin.categories.form.validation.name_too_long')),
    ),
    slug: v.pipe(
      v.string(),
      v.check((value: string) => value.trim().length > 0, t('admin.categories.form.validation.slug_required')),
      v.maxLength(CATEGORY_SLUG_MAX_CHARS, t('admin.categories.form.validation.slug_too_long')),
      v.check((value: string) => SLUG_PATTERN.test(value), t('admin.categories.form.validation.slug_invalid')),
    ),
  })
}

/** Trims the name and normalizes the slug the same way the backend does. */
export function buildCategoryPayload(values: CategoryFormValues): CategoryFormValues {
  return {
    name: values.name.trim(),
    slug: values.slug.trim().toLowerCase(),
  }
}

/** Maps a persisted category into the form inputs. */
export function categoryToFormValues(category: Category): CategoryFormValues {
  return { name: category.name, slug: category.slug }
}