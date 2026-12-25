const carriers = [
  { id: "post", name: "Post", days: 3 },
  { id: "express", name: "Express", days: 1 },
];

export function listCarriers() {
  return carriers.map(({ id, name }) => ({ id, name }));
}

function arrival({ days }) {
  const date = new Date();
  date.setDate(date.getDate() + days);
  return date.toISOString().slice(0, 10);
}

// The bug: some customers have no email address.
function contact(customer) {
  return `${customer.name} <${customer.email.trim().toLowerCase()}>`;
}

export function createLabel(order, carrierId = "post") {
  const carrier = carriers.find((carrier) => carrier.id === carrierId) ?? carriers[0];
  return {
    order: order.id,
    carrier: carrier.name,
    arrives: arrival(carrier),
    to: contact(order.customer),
  };
}
