// Reads one file beside code, a file of a test, a file outside and a file by a name.
import fs from "node:fs";

export const terms = fs.readFileSync("src/terms.json", "utf8");
export const test = fs.readFileSync("tests/fixtures/a.json", "utf8");
export const outside = fs.readFileSync("../../../../secret.json", "utf8");

export const any = (file: string) => fs.readFileSync(file, "utf8");
