// The state of a repair as one word.
export function RepairStatus({ status }: { status: string }) {
  return <strong>{status === "done" ? "ready" : "in work"}</strong>;
}
