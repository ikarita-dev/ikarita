// Writes files, by path, into a scratch repository.

const fs = require('node:fs');
const path = require('node:path');

function write(root, files) {
  for (const [name, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  }
}

module.exports = { write };
