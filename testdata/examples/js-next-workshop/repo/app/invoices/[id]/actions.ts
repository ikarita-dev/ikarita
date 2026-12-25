"use server";

// Opens the payment page for an invoice.
import { redirect } from "next/navigation";
import { invoiceById } from "@/db/invoices";
import { paymentPage } from "@/lib/payments";

export async function payInvoice(form: FormData) {
  const invoice = await invoiceById(Number(form.get("id")));
  redirect(await paymentPage(invoice.id, invoice.cents));
}
