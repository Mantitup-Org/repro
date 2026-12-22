const campaigns = new Map([
  ["WELCOME10", { active: true }],
  ["SPRING", { active: false }],
]);

export function isActive(code) {
  return campaigns.get(code)?.active ?? false;
}

export function discountFor(order, subtotal) {
  const code = order.coupon.code;
  if (!isActive(code)) {
    return 0;
  }
  return Math.round((subtotal * order.coupon.percent) / 100);
}
