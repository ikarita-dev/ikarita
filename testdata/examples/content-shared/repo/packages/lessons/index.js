// The lessons of the school.
const fs = require("node:fs");
const path = require("node:path");

exports.lessons = () => fs.readdirSync(path.join(__dirname, "../../content/lessons"));
