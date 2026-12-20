const store = "Corner Shop";
const currency = "USD";
const cart = { total: 25, items: ["tea"] };
const shipping = cart.total > 20 ? 0 : 5;
const summary = store + ": " + cart.items.join(", ");

function formatCoupon(order) {
  const label = "Coupon";
  const code = order.coupon.code;
  return label + ": " + code;
}

console.log(summary);
console.log(formatCoupon(cart));
console.log(currency, cart.total + shipping);
