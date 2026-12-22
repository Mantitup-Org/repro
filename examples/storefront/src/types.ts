export type Category = 'tea' | 'coffee' | 'equipment'

export interface Product {
  id: string
  name: string
  category: Category
  priceInCents: number
  stock: number
}

export interface CartLine {
  product: Product
  quantity: number
}
