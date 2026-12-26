// The customers, by name.
import { allCustomers } from "@/db/customers";

export default async function Customers() {
  const customers = await allCustomers();
  return <ul>{customers.map((own) => <li key={own.id}><a href={`/customers/${own.id}`}>{own.name}</a></li>)}</ul>;
}
