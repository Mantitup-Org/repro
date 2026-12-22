import type { Category } from '../types.ts'

const OPTIONS: (Category | 'all')[] = ['all', 'tea', 'coffee', 'equipment']

interface FiltersProps {
  selected: Category | 'all'
  onSelect: (category: Category | 'all') => void
}

export function Filters({ selected, onSelect }: FiltersProps) {
  return (
    <nav>
      {OPTIONS.map((option) => (
        <button key={option} disabled={option === selected} onClick={() => onSelect(option)}>
          {option}
        </button>
      ))}
    </nav>
  )
}
