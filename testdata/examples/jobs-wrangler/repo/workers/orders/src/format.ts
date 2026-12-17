/** The text of an order. It is not the main of the Worker: no handler. */
export default {
  fetch(order: { id: string }): string {
    return `order ${order.id}`;
  },
};
