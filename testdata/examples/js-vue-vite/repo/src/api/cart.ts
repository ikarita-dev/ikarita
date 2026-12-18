// The cart of the person, from the shop server.

export async function loadCart() {
  const answer = await fetch("/api/cart");
  return answer.json();
}
