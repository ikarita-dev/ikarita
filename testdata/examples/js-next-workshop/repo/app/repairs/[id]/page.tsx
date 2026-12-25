// One repair with its state.
import { RepairStatus } from "@/components/repair-status";
import { repairById } from "@/db/repairs";
import { finishRepair } from "./actions";

export default async function Repair({ params }: { params: Promise<{ id: string }> }) {
  const repair = await repairById(Number((await params).id));
  return <form action={finishRepair}><h1>{repair.work}</h1><RepairStatus status={repair.status} /><button name="id" value={repair.id}>The bike is ready</button></form>;
}
