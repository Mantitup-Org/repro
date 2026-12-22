import { formatMoney } from '../lib/money.ts'
import type { Product } from '../types.ts'

interface ProductCardProps {
  product: Product
  onAdd: (product: Product) => void
}

export function ProductCard({ product, onAdd }: ProductCardProps) {
  const soldOut = product.stock === 0
  return (
    <li>
      <h2>{product.name}</h2>
      <p>{formatMoney(product.priceInCents)}</p>
      <button disabled={soldOut} onClick={() => onAdd(product)}>
        {soldOut ? 'Sold out' : 'Add to cart'}
      </button>
    </li>
  )
}
