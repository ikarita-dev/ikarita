import { send } from "./mail";
import { picture } from "./forecast";
import { search } from "./images";
import { repo } from "./repo";
import { BOOKING } from "./links";
import { icon } from "./svg";
import { local } from "./local";
import { note } from "./notes";
import { regional } from "./dyn";
import { forms } from "./client";

export async function main(day: string) {
  await send("a@example.com");
  await picture(day);
  await search("moon");
  await repo("acme/shop");
  await local();
  await regional("eu");
  await forms.get("/forms");
  return [BOOKING, icon(), note];
}
