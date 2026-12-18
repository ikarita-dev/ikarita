"use client";

export function Form() {
  async function send() {
    await fetch("/api/orders", { method: "POST" });
    await fetch("/api/missing");
  }
  return <button onClick={send}>Order</button>;
}
