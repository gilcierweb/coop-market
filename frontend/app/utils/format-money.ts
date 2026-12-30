export function formatCentsBRL(value: unknown): string {
  if (value === null || value === undefined || value === '') return '-'
  const amount = typeof value === 'number' ? value : Number(value)
  if (Number.isNaN(amount)) return String(value)
  return new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(amount / 100)
}
