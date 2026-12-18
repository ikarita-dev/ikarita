export function GET() {
  return new Response("[]");
}

export async function POST({ request }: { request: Request }) {
  return new Response(await request.text());
}

export function fallback() {
  return new Response(null, { status: 405 });
}
