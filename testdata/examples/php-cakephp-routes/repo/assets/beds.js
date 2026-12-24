// Shows the beds of the garden.
export function allBeds() {
  return fetch('/garden-beds/view-all');
}

export function count() {
  return fetch('/api/harvests');
}
