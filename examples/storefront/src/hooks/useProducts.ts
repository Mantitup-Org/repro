import { useEffect, useState } from 'react'
import { fetchProducts } from '../lib/catalog.ts'
import type { Category, Product } from '../types.ts'

export function useProducts(category: Category | 'all') {
  const [products, setProducts] = useState<Product[]>([])
  const [loading, setLoading] = useState(true)

  useEffect(() => {
    let cancelled = false
    setLoading(true)
    fetchProducts(category).then((found) => {
      if (cancelled) return
      setProducts(found)
      setLoading(false)
    })
    return () => {
      cancelled = true
    }
  }, [category])

  return { products, loading }
}
