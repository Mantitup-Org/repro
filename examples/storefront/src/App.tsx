import { useState } from 'react'
import { CartSummary } from './components/CartSummary.tsx'
import { Filters } from './components/Filters.tsx'
import { Header } from './components/Header.tsx'
import { ProductList } from './components/ProductList.tsx'
import { useCart } from './hooks/useCart.ts'
import { useProducts } from './hooks/useProducts.ts'
import type { Category } from './types.ts'

export default function App() {
  const [category, setCategory] = useState<Category | 'all'>('all')
  const { products, loading } = useProducts(category)
  const cart = useCart()

  return (
    <>
      <Header itemCount={cart.itemCount} />
      <main>
        <Filters selected={category} onSelect={setCategory} />
        {loading ? <p>Loading…</p> : <ProductList products={products} onAdd={cart.add} />}
        <CartSummary lines={cart.lines} onRemove={cart.remove} onClear={cart.clear} />
      </main>
    </>
  )
}
