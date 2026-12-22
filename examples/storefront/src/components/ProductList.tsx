import type { Product } from '../types.ts'
import { ProductCard } from './ProductCard.tsx'

interface ProductListProps {
  products: Product[]
  onAdd: (product: Product) => void
}

export function ProductList({ products, onAdd }: ProductListProps) {
  return (
    <ul className="products">
      {products.map((product) => (
        <ProductCard key={product.id} product={product} onAdd={onAdd} />
      ))}
    </ul>
  )
}
