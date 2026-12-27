import { waiting } from "./waiting";
import { sendMail } from "@bike-desk/mail";
export default {
  async scheduled(_event: unknown, env: { SENT: KVNamespace; MAIL_KEY: string }) {
    for (const owner of await waiting(env.SENT)) await sendMail(env.MAIL_KEY, owner);
  },
};
