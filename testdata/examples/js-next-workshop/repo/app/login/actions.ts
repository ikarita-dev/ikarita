"use server";

// Checks the code of a mechanic and opens a session.
import { redirect } from "next/navigation";
import { openSession } from "@/lib/session";

export async function login(_: string | null, form: FormData) {
  if (!(await openSession(String(form.get("email")), String(form.get("code"))))) return "This code is not correct.";
  redirect("/");
}
