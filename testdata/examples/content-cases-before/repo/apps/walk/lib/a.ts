// Reads the notes; it and b.ts import each other.
import fs from "node:fs";
import { b } from "./b";

export const a = () => b ?? fs.readdirSync("notes");
