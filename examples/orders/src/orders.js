export const orders = [
  {
    id: "A-1001",
    customer: "Ada",
    lines: [
      { sku: "mug", cents: 1200, quantity: 2 },
      { sku: "tea", cents: 650, quantity: 3 },
    ],
    coupon: { code: "WELCOME10", percent: 10 },
  },
  {
    id: "A-1002",
    customer: "Grace",
    lines: [{ sku: "kettle", cents: 4900, quantity: 1 }],
    coupon: { code: "SPRING", percent: 5 },
  },
  {
    id: "A-1003",
    customer: "Linus",
    lines: [
      { sku: "tea", cents: 650, quantity: 1 },
      { sku: "honey", cents: 890, quantity: 2 },
    ],
  },
];
