import { formatMoney } from '../lib/money.ts'

interface PriceProps {
  label: string
  cents: number
}

export function Price({ label, cents }: PriceProps) {
  return (
    <p>
      {label}: <strong>{formatMoney(cents)}</strong>
    </p>
  )
}
