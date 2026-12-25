const WIDTH = 32;

export function heading(text) {
  return `${text}\n${"=".repeat(WIDTH)}`;
}

export function row(name, value) {
  return `${name}:${value.padStart(WIDTH - name.length - 1)}`;
}

export function money(amount) {
  return amount.toFixed(2);
}
