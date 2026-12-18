export default function handler(_req: unknown, res: { json: (x: object) => void }) {
  res.json({ hello: "world" });
}
