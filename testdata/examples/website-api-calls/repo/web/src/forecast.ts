export function forecast(q: string) {
  return fetch(`/api/forecast${q}`);
}
