// The payment of an invoice with Stripe.
import Stripe from "stripe";

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY ?? "");

export async function paymentPage(invoice: number, cents: number) {
  const session = await stripe.checkout.sessions.create({
    mode: "payment",
    client_reference_id: String(invoice),
    line_items: [{ quantity: 1, price_data: { currency: "eur", unit_amount: cents, product_data: { name: "Repair" } } }],
  });
  return session.url ?? "/";
}

export function paidInvoice(body: string, signature: string) {
  const event = stripe.webhooks.constructEvent(body, signature, process.env.STRIPE_WEBHOOK_SECRET ?? "");
  return event.type === "checkout.session.completed" ? Number(event.data.object.client_reference_id) : null;
}
