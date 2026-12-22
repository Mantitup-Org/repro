import type { Category, Product } from '../types.ts'

const PRODUCTS: Product[] = [
  { id: 'earl-grey', name: 'Earl Grey', category: 'tea', priceInCents: 650, stock: 12 },
  { id: 'sencha', name: 'Sencha', category: 'tea', priceInCents: 890, stock: 4 },
  { id: 'house-blend', name: 'House Blend', category: 'coffee', priceInCents: 1250, stock: 20 },
  { id: 'kettle', name: 'Kettle', category: 'equipment', priceInCents: 4900, stock: 0 },
]

export async function fetchProducts(category: Category | 'all'): Promise<Product[]> {
  await new Promise((resolve) => setTimeout(resolve, 200))
  return PRODUCTS.filter((product) => category === 'all' || product.category === category)
}
