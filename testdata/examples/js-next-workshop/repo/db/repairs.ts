// The repairs, from the start to the end.
import { eq, ne } from "drizzle-orm";
import { db } from "./client";
import { repairs } from "./schema";

export const openRepairs = () => db.select().from(repairs).where(ne(repairs.status, "collected"));

export async function repairById(id: number) {
  const [repair] = await db.select().from(repairs).where(eq(repairs.id, id));
  return repair;
}

export async function addRepair(bike: number, work: string) {
  const [repair] = await db.insert(repairs).values({ bike, work, status: "open" }).returning();
  return repair.id;
}

export async function endRepair(id: number) {
  const [repair] = await db.update(repairs).set({ status: "done" }).where(eq(repairs.id, id)).returning();
  return repair;
}
