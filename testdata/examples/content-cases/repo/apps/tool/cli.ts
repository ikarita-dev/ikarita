// Prints each word.
import fs from "node:fs";

console.log(fs.readFileSync("words/en.txt", "utf8"));
