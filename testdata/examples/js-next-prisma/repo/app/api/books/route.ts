import { prisma } from '../../../lib/db';

export async function GET() {
  return Response.json(await prisma.book.findMany());
}

export async function DELETE(request: Request) {
  const { id } = await request.json();
  await prisma.book.delete({ where: { id } });
  return new Response(null, { status: 204 });
}
