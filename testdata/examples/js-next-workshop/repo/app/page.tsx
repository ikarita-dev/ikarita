// The repairs of today.
import { RepairStatus } from "@/components/repair-status";
import { openRepairs } from "@/db/repairs";

export default async function Today() {
  const repairs = await openRepairs();
  return <ul>{repairs.map((repair) => <li key={repair.id}>{repair.work} <RepairStatus status={repair.status} /></li>)}</ul>;
}
