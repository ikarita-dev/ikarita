// Finds a lesson by a word.
import { lessons } from "../../../lib/content";

export function GET() {
  return Response.json(lessons());
}
