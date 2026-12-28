import { allBikes } from "../../db/repairs";
import { euros } from "@bike-desk/money";
export default async function Bikes() {
  return <ul>{(await allBikes()).map((bike) => <li key={bike.id}>{bike.name} {euros(bike.price)}</li>)}</ul>;
}
