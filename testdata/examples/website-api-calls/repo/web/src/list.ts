export function list() {
  return fetch("/api/items?limit=5");
}
