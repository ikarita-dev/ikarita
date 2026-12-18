/** The Worker of the orders: it takes each order and handles the queue. */

interface Env {
  ORDERS: { send(body: unknown): Promise<void> };
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    await env.ORDERS.send(await request.json());
    return new Response("queued");
  },

  async queue(batch: { messages: unknown[] }): Promise<void> {
    console.log(`orders: ${batch.messages.length}`);
  },
};
