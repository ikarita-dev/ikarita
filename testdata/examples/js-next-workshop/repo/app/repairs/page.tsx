// All repairs that are not collected yet.
import { RepairStatus } from "@/components/repair-status";
import { openRepairs } from "@/db/repairs";

export default async function Repairs() {
  const repairs = await openRepairs();
  return <ul>{repairs.map((own) => <li key={own.id}><a href={`/repairs/${own.id}`}>{own.work}</a> <RepairStatus status={own.status} /></li>)}</ul>;
}
