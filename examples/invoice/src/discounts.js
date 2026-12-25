const steps = [
  { from: 10, rate: 0.1 },
  { from: 3, rate: 0.05 },
];

export function discountRate(count) {
  const step = steps.find((candidate) => count >= candidate.from);
  return step ? step.rate : 0;
}
