// The bikes that match a text, for the search.
import { bikesLike } from "@/db/bikes";

export async function GET(request: Request) {
  return Response.json(await bikesLike(new URL(request.url).searchParams.get("text") ?? ""));
}
