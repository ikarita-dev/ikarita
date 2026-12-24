// The reference page of the speed test (12g, "The size and the speed";
// D712): a fixed piece of work of the same kind as the page, so that the
// test measures the page and not the machine. It is the released view of
// one version, whose files never change (D84), with the snapshot of
// `example-fleet` of that day in its data block, as the live map of the
// site has it. Never make it newer to let a test pass: then a page that
// gets slower a little in each release would never fail.

const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');
const { NAME, ROOT } = require('./repo');

const VERSION = '0.1.0-alpha.22';
const VIEW = path.join(ROOT, 'share-service', 'assets', 'v', VERSION);
const SNAPSHOT = path.join(__dirname, 'fleet-10.json.gz');

function inlined(page, tag, block) {
  if (page.split(tag).length !== 2) throw new Error(`the view of ${VERSION} does not have ${tag} one time`);
  return page.replace(tag, () => block);
}

// The text of the reference page: one file with everything inline, as the
// page of `open --out`.
function referencePage() {
  const read = (file) => fs.readFileSync(path.join(VIEW, file), 'utf8');
  const at = (file) => `/v/${VERSION}/${file}`;
  const data = zlib.gunzipSync(fs.readFileSync(SNAPSHOT)).toString('utf8').trim().replaceAll('<', '\\u003c');
  let page = read('view.html');
  page = inlined(page, `<script src="${at('ground.js')}"></script>`, `<script>${read('ground.js')}</script>`);
  page = inlined(page, `<link rel="stylesheet" href="${at('view.css')}">`, `<style>${read('view.css')}</style>`);
  return inlined(
    page,
    `<script src="${at('view.js')}"></script>`,
    `<script type="application/json" id="${NAME}-data">${data}</script>\n<script>${read('view.js')}</script>`,
  );
}

module.exports = { referencePage };
