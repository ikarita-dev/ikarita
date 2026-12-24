// Loads the cakes of the bakery and changes an order.
export async function loadCakes() {
  return (await fetch('/api/cakes')).json();
}

export function changeOrder(id, data) {
  return fetch(`/admin/orders/${id}`, { method: 'PATCH', body: data });
}

export function pay(order) {
  return fetch('/pay/' + order, { method: 'POST' });
}
