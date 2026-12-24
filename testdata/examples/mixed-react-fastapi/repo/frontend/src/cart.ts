/** @file Puts an item in the cart. */
export async function addToCart(cart: number, item: number) {
  await fetch(`/api/v1/carts/${cart}/items`, { method: "POST", body: String(item) });
  await fetch("/metrics", { method: "POST" });
}
