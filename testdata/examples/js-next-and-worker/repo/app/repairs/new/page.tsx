import { startRepair } from "./actions";
export default function NewRepair() {
  return <form action={startRepair}><input name="work" /><button>Start</button></form>;
}
