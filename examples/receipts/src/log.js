export function note(text) {
  const time = new Date().toISOString().slice(11, 19);
  console.log(`${time} ${text}`);
}
