export function search(q: string) {
  return fetch("https://images-api.nasa.gov/search?q=" + q);
}
