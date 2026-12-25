// The customers with their bikes.
import { eq } from "drizzle-orm";
import { db } from "./client";
import { bikes, customers } from "./schema";

export const allCustomers = () => db.select().from(customers).orderBy(customers.name);

export async function customerWithBikes(id: number) {
  const [customer] = await db.select().from(customers).where(eq(customers.id, id));
  return { customer, bikes: await db.select().from(bikes).where(eq(bikes.customer, id)) };
}

export async function emailOfRepairOwner(bike: number) {
  const [owner] = await db.select().from(customers).innerJoin(bikes, eq(bikes.customer, customers.id)).where(eq(bikes.id, bike));
  return owner.customers.email;
}
