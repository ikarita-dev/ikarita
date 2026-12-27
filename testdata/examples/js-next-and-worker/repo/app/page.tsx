import { openRepairs } from "../db/repairs";
export default async function Home() {
  return <h1>{(await openRepairs()).length} open repairs</h1>;
}
