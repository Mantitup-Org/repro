import { useCallback, useMemo, useState } from 'react'
import type { CartLine, Product } from '../types.ts'

export function useCart() {
  const [lines, setLines] = useState<CartLine[]>([])

  const add = useCallback((product: Product) => {
    setLines((current) => {
      const existing = current.find((line) => line.product.id === product.id)
      if (!existing) {
        return [...current, { product, quantity: 1 }]
      }
      return current.map((line) =>
        line === existing ? { ...line, quantity: line.quantity + 1 } : line,
      )
    })
  }, [])

  const remove = useCallback((productId: string) => {
    setLines((current) => current.filter((line) => line.product.id !== productId))
  }, [])

  const clear = useCallback(() => setLines([]), [])
  const itemCount = useMemo(() => lines.reduce((sum, line) => sum + line.quantity, 0), [lines])

  return { lines, itemCount, add, remove, clear }
}
