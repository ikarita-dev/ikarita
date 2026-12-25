// The e-mail that says that a bike is ready.
import nodemailer from "nodemailer";
import { emailOfRepairOwner } from "@/db/customers";
import { repairById } from "@/db/repairs";

const server = nodemailer.createTransport(process.env.SMTP_URL ?? "");

export async function sendBikeReady(id: number) {
  const repair = await repairById(id);
  const to = await emailOfRepairOwner(repair.bike);
  await server.sendMail({ to, subject: "Your bike is ready", text: repair.work });
}
