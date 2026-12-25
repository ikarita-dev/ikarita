"use server";

// Ends a repair, makes its invoice and tells the customer.
import { redirect } from "next/navigation";
import { addInvoice } from "@/db/invoices";
import { endRepair } from "@/db/repairs";
import { sendBikeReady } from "@/lib/mail";

export async function finishRepair(form: FormData) {
  const repair = await endRepair(Number(form.get("id")));
  const invoice = await addInvoice(repair.id);
  await sendBikeReady(repair.id);
  redirect(`/invoices/${invoice}`);
}
