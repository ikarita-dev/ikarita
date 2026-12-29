import { prisma } from '../lib/db';

export default async function Page() {
  const books = await prisma.book.findMany();
  return <ul>{books.map((book) => <li key={book.id}>{book.title}</li>)}</ul>;
}
