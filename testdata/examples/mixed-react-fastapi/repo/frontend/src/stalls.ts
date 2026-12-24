/** @file Asks for the stalls and shows them. */
export async function showStalls() {
  const answer = await fetch("/api/v1/stalls/");
  return answer.json();
}
