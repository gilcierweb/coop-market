/**
 * Low-stock rule mirrored from the backend InventoryService report: a
 * product is low when its cached balance is strictly below its minimum
 * threshold (equal to the minimum is still sufficient).
 */
export function isBelowMinimum(
  stockQuantity: number,
  minStockQuantity: number,
): boolean {
  return stockQuantity < minStockQuantity
}
