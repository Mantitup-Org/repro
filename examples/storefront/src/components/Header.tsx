interface HeaderProps {
  itemCount: number
}

export function Header({ itemCount }: HeaderProps) {
  const label = itemCount === 1 ? 'item' : 'items'
  return (
    <header>
      <h1>Corner Shop</h1>
      <p>
        {itemCount} {label} in your cart
      </p>
    </header>
  )
}
