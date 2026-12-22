import type { Cents } from "./money";

export interface Product {
  sku: string;
  name: string;
  price: Cents;
  taxable: boolean;
}

export const catalog: Record<string, Product> = {
  mug: { sku: "mug", name: "Mug", price: 1250, taxable: true },
  tea: { sku: "tea", name: "Green tea", price: 675, taxable: false },
  book: { sku: "book", name: "Cookbook", price: 2399, taxable: true },
};

export function find(sku: string): Product {
  const product = catalog[sku];
  if (!product) {
    throw new Error(`Unknown product ${sku}`);
  }
  return product;
}
