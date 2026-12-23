// Reads the lessons and the glossary from the content folder.
import fs from "node:fs";
import path from "node:path";

const CONTENT = path.join(process.cwd(), "content");

export function lesson(slug: string): string {
  return fs.readFileSync(path.join(CONTENT, "lessons", `${slug}.mdx`), "utf8");
}

export function lessons(): string[] {
  return fs.readdirSync(path.join(CONTENT, "lessons"));
}
