// The bikes with their repairs.
import { eq, ilike } from "drizzle-orm";
import { db } from "./client";
import { bikes, repairs } from "./schema";

export const allBikes = () => db.select().from(bikes);
export const bikesLike = (text: string) => db.select().from(bikes).where(ilike(bikes.brand, `%${text}%`));

export async function bikeWithRepairs(id: number) {
  const [bike] = await db.select().from(bikes).where(eq(bikes.id, id));
  return { bike, repairs: await db.select().from(repairs).where(eq(repairs.bike, id)) };
}
