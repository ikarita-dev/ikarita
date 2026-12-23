// Reads the lessons.
import fs from "node:fs";

export const lessons = () => fs.readdirSync("content/lessons");
