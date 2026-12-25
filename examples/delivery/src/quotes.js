const zones = { DE: 1, FR: 1, US: 3 };

export function quote(weight = 1, country = "DE") {
  const zone = zones[country] ?? 4;
  const price = 4 + weight * 0.8 * zone;
  return { zone, price: price.toFixed(2) };
}
