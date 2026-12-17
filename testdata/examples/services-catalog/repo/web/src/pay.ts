// Takes the payment of an order.
import Stripe from "stripe";

const client = new Stripe(process.env.STRIPE_SECRET_KEY ?? "");

export async function pay(_browser: unknown, amount: number): Promise<string> {
  const intent = await client.paymentIntents.create({ amount, currency: "eur" });
  return intent.id;
}
