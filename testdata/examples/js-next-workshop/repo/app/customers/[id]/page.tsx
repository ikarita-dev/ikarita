// One customer with the bikes.
import { customerWithBikes } from "@/db/customers";

export default async function Customer({ params }: { params: Promise<{ id: string }> }) {
  const { customer, bikes } = await customerWithBikes(Number((await params).id));
  return <main><h1>{customer.name}</h1>{bikes.map((bike) => <p key={bike.id}>{bike.brand}</p>)}</main>;
}
