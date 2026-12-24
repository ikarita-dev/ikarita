// Lends a book from its page.
export function lend(id) {
  return fetch(`/books/${id}/loan`, { method: 'POST' });
}
