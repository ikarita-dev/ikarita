import { Resend } from "resend";

const API = "https://api.resend.com";

export async function send(to: string) {
  const resend = new Resend(process.env.RESEND_API_KEY);
  await fetch(`${API}/emails`, { method: "POST", body: JSON.stringify({ to }) });
  return resend;
}
