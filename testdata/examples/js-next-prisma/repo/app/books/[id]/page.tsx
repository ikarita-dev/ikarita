import { prisma } from '../../../lib/db';
import { addOpinion } from './actions';

export default async function Page({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const book = await prisma.book.findUnique({ where: { id: Number(id) }, include: { opinions: true } });
  return <form action={addOpinion}><h1>{book?.title}</h1><input name="text" /></form>;
}
