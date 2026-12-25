"use server";

// Starts a repair.
import { redirect } from "next/navigation";
import { addRepair } from "@/db/repairs";

export async function startRepair(form: FormData) {
  const id = await addRepair(Number(form.get("bike")), String(form.get("work")));
  redirect(`/repairs/${id}`);
}
