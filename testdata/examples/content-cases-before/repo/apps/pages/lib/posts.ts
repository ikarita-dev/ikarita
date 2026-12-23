// Reads the posts.
import fs from "node:fs";

export const posts = () => fs.readdirSync("posts");
