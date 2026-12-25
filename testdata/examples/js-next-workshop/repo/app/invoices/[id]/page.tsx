// One invoice, with the button to pay it.
import { Price } from "@/components/price";
import { invoiceById } from "@/db/invoices";
import { payInvoice } from "./actions";

export default async function Invoice({ params }: { params: Promise<{ id: string }> }) {
  const invoice = await invoiceById(Number((await params).id));
  return <form action={payInvoice}><Price cents={invoice.cents} /><button name="id" value={invoice.id}>Pay</button></form>;
}
