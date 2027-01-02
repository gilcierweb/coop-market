// Numeric field predicates shared by the admin form schemas.
//
// Vue 3 casts `<input type="number" v-model>` values to number on every
// input event (runtime-dom vModelText casts when `el.type === "number"`),
// while untouched initial values are strings. Validation therefore accepts
// both shapes and coerces with Number, the same coercion the payload
// builders apply. Every predicate takes `unknown` so a valibot field can be
// based on `v.unknown()` instead of `v.string()`.

/** True for a present, finite numeric value (''/null/undefined are empty). */
export function hasNumericValue(value: unknown): boolean {
  if (value === '' || value === null || value === undefined) return false
  return Number.isFinite(Number(value))
}

/** Integer at or above `minimum`; empty or non-numeric values fail. */
export function isIntegerAtLeast(value: unknown, minimum: number): boolean {
  if (value === '' || value === null || value === undefined) return false
  const parsed = Number(value)
  return Number.isInteger(parsed) && parsed >= minimum
}

/** Integer inside the inclusive range; empty or non-numeric values fail. */
export function isIntegerBetween(value: unknown, minimum: number, maximum: number): boolean {
  if (value === '' || value === null || value === undefined) return false
  const parsed = Number(value)
  return Number.isInteger(parsed) && parsed >= minimum && parsed <= maximum
}

/** Empty is allowed (maps to the field default); a present value must be a valid integer at or above `minimum`. */
export function optionalIntegerAtLeast(value: unknown, minimum: number): boolean {
  if (value === '' || value === null || value === undefined) return true
  const parsed = Number(value)
  return Number.isInteger(parsed) && parsed >= minimum
}
