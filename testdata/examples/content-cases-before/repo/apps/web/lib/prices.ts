// Reads the prices of the shop.
import fs from "node:fs";
import path from "node:path";

export const prices = () => fs.readFileSync(path.join(__dirname, "../../shop/public/data/prices.json"), "utf8");
