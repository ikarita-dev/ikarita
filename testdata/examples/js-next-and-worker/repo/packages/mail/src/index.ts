import { Resend } from "resend";
export const sendMail = (key: string, to: string) =>
  new Resend(key).emails.send({ from: "desk@example.com", to, subject: "Your bike is ready", text: "Please come." });
