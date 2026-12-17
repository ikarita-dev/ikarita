// Sends the mail of an order.
import nodemailer from "nodemailer";

const transport = nodemailer.createTransport({ host: process.env.SMTP_HOST });

export async function notify(text: string): Promise<void> {
  await transport.sendMail({ to: "shop@example.com", text });
}
