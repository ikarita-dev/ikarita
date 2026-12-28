import { eq } from "drizzle-orm";
import { db } from "./client";
import { bikes, repairs } from "./schema";
export const allBikes = () => db.select().from(bikes);
export const openRepairs = () => db.select().from(repairs).where(eq(repairs.state, "open"));
export const addRepair = (work: string) => db.insert(repairs).values({ work, state: "open" });
