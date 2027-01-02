/**
 * Shared form-layer types. Kept in one module so Nuxt's util auto-import
 * does not see the same exported type declared from several form utils.
 */

/** Translate function shape the schema builders need; vue-i18n `t` fits. */
export type Translate = (key: string, named?: Record<string, unknown>) => string
