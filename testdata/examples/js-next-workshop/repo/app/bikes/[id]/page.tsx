// One bike with its repairs.
import { RepairStatus } from "@/components/repair-status";
import { bikeWithRepairs } from "@/db/bikes";

export default async function Bike({ params }: { params: Promise<{ id: string }> }) {
  const { bike, repairs } = await bikeWithRepairs(Number((await params).id));
  return <main><h1>{bike.brand}</h1>{repairs.map((own) => <RepairStatus key={own.id} status={own.status} />)}</main>;
}
