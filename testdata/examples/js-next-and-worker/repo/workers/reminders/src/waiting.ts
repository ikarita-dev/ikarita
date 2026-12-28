export async function waiting(sent: KVNamespace) {
  const { keys } = await sent.list({ prefix: "waiting:" });
  return keys.map((key) => key.name.slice(8));
}
