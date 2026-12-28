"use server";
import { addRepair } from "../../../db/repairs";
export async function startRepair(form: FormData) {
  await addRepair(String(form.get("work")));
}
