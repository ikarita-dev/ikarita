'use server';

import { prisma } from '../../../lib/db';

export async function addOpinion(form: FormData) {
  await prisma.opinion.create({ data: { text: String(form.get('text')), bookId: Number(form.get('book')) } });
}
