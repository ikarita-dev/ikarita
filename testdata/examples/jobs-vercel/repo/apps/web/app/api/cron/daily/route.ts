/** Sends the report of the day. */
export async function GET(): Promise<Response> {
  return new Response("daily");
}
