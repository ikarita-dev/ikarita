// The invoices of the repairs.
import { eq } from "drizzle-orm";
import { db } from "./client";
import { invoices } from "./schema";

export async function invoiceById(id: number) {
  const [invoice] = await db.select().from(invoices).where(eq(invoices.id, id));
  return invoice;
}

export async function addInvoice(repair: number) {
  const [invoice] = await db.insert(invoices).values({ repair, cents: 4500, paid: false }).returning();
  return invoice.id;
}

export const setPaid = (id: number) => db.update(invoices).set({ paid: true }).where(eq(invoices.id, id));
