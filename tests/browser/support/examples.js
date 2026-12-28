// The five maps of the page Examples, in a page in a file of this build: the
// site shows them with a view that is released (D1113).

const fs = require('node:fs');
const path = require('node:path');
const { ROOT } = require('./repo');
const { pages, snapshotText, fileUrl } = require('./page');

const FOLDER = path.join(ROOT, 'share-service/site/examples');
const EXAMPLES = fs.readdirSync(FOLDER).filter((name) => name.endsWith('.json')).map((name) => name.slice(0, -5));

const mapOf = (name) => JSON.parse(fs.readFileSync(path.join(FOLDER, `${name}.json`), 'utf8'));

// Writes the page of a map and gives its address.
function pageOf(data, file) {
  const text = JSON.stringify(data).replaceAll('<', '\\u003c');
  fs.writeFileSync(file, fs.readFileSync(pages().shop, 'utf8').replace(snapshotText(pages().shop), () => text));
  return fileUrl(file);
}

module.exports = { EXAMPLES, mapOf, pageOf };
