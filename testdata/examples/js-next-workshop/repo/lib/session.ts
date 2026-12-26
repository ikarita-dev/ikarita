// The session of a mechanic.
import { cookies } from "next/headers";
import { and, eq } from "drizzle-orm";
import { db } from "@/db/client";
import { mechanics, sessions } from "@/db/schema";

export async function openSession(email: string, code: string) {
  const [mechanic] = await db.select().from(mechanics).where(and(eq(mechanics.email, email), eq(mechanics.code, code)));
  if (!mechanic) return false;
  const id = crypto.randomUUID();
  await db.insert(sessions).values({ id, mechanic: mechanic.id, end: new Date(Date.now() + 43_200_000) });
  (await cookies()).set("session", id, { httpOnly: true, sameSite: "lax" });
  return true;
}
