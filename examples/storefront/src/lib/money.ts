import type { CartLine } from '../types.ts'

const formatter = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' })

export function formatMoney(cents: number): string {
  return formatter.format(cents / 100)
}

export function subtotal(lines: CartLine[]): number {
  return lines.reduce((sum, line) => sum + line.product.priceInCents * line.quantity, 0)
}
