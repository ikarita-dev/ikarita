// All bikes, with a search.
import { BikeSearch } from "@/components/bike-search";
import { allBikes } from "@/db/bikes";

export default async function Bikes() {
  return <BikeSearch bikes={await allBikes()} />;
}
