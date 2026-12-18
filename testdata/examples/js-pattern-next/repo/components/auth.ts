export function handler() {
  const answer = () => Response.json({});
  return { GET: answer, POST: answer };
}
