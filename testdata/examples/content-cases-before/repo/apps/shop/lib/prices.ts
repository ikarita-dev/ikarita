// Reads the prices that the website also serves.
import fs from "node:fs";

export const prices = () => fs.readFileSync("public/data/prices.json", "utf8");
