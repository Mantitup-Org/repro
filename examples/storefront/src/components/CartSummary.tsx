import { formatMoney, subtotal } from '../lib/money.ts'
import type { CartLine } from '../types.ts'
import { Price } from './Price.tsx'

interface CartSummaryProps {
  lines: CartLine[]
  onRemove: (productId: string) => void
  onClear: () => void
}

export function CartSummary({ lines, onRemove, onClear }: CartSummaryProps) {
  if (lines.length === 0) {
    return <p>Your cart is empty.</p>
  }
  const total = formatMoney(subtotal(lines))
  return (
    <section>
      <h2>Cart</h2>
      <ul>
        {lines.map(({ product, quantity }) => (
          <li key={product.id}>
            {quantity} × {product.name}{' '}
            <button onClick={() => onRemove(product.id)}>Remove</button>
          </li>
        ))}
      </ul>
      <Price label="Total" cents={total} />
      <button onClick={onClear}>Empty cart</button>
    </section>
  )
}
