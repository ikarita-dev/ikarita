// The message of the payment service: an invoice is paid.
import { setPaid } from "@/db/invoices";
import { paidInvoice } from "@/lib/payments";

export async function POST(request: Request) {
  const invoice = paidInvoice(await request.text(), request.headers.get("stripe-signature") ?? "");
  if (invoice) await setPaid(invoice);
  return new Response(null, { status: 204 });
}
