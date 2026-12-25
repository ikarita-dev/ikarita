// The form for a new repair.
import { RepairForm } from "@/components/repair-form";
import { allBikes } from "@/db/bikes";
import { startRepair } from "./actions";

export default async function NewRepair() {
  return <RepairForm bikes={await allBikes()} action={startRepair} />;
}
