const DAY = 24 * 60 * 60 * 1000;

export function dueDate(start, days) {
  return new Date(Date.parse(start) + days * DAY).toISOString().slice(0, 10);
}
