const rates = {
  NL: 0.21,
  DE: 0.19,
  FR: 0.2,
};

export function taxRate(country) {
  return rates[country] ?? 0;
}
