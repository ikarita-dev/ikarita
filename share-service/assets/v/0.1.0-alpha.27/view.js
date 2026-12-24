/* ikarita 0.1.0-alpha.27 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
"use strict";
(function () {
// The DOM helpers (12a): a text of the data is a text node or an
// attribute value; the script never writes HTML.

// The namespace of SVG elements: a name, not an address to load.
const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

// Appends text, nodes and lists of them; null, undefined and false add
// nothing.
function append(node, content) {
  if (Array.isArray(content)) for (const item of content) append(node, item);
  else if (content !== undefined && content !== null && content !== false) node.append(content);
  return node;
}

function filled(node, attributes, content) {
  for (const [key, value] of Object.entries(attributes || {})) node.setAttribute(key, String(value));
  return append(node, content);
}

function element(tag, className, content, attributes) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return filled(node, attributes, content);
}

// A path or a route that breaks only after a `/` (D444).
function breakable(text, after = /(?<=\/)/) {
  return text.split(after).map((piece) => [piece, element('wbr')]);
}

function svgElement(tag, attributes, content) {
  return filled(document.createElementNS(SVG_NAMESPACE, tag), attributes, content);
}

function actionButton(className, content, act, attributes) {
  const node = element('button', className, content, { type: 'button', ...attributes });
  node.addEventListener('click', act);
  return node;
}

const byId = (id) => document.getElementById(id);

// A choice that the browser keeps when it can: a private window keeps
// none, and its value is then null.
function keep(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch (error) {
    // Not kept.
  }
}

function kept(key) {
  try {
    return localStorage.getItem(key);
  } catch (error) {
    return null;
  }
}

// `light(true)` for the pointer over or the focus in a node, `light(false)`
// when it goes out.
function onHover(node, light) {
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    node.addEventListener(type, light(on));
  }
}

function plural(count, one, many) {
  return count === 1 ? `1 ${one}` : `${count} ${many}`;
}

// A text with each part between two backticks in the code style, without
// the backticks (12b, "The text of a box of the level").
function withCode(text) {
  const pieces = String(text).split('`');
  if (pieces.length % 2 === 0) return [String(text)];
  return pieces.map((piece, index) => (index % 2 === 1 ? element('code', null, piece) : piece))
    .filter((piece) => piece !== '');
}

// The byte order of two texts: the order of their UTF-8 bytes, which is
// the order of their code points (the order of the stable names, 02c).
function codeOrder(a, b) {
  const [x, y] = [[...a], [...b]];
  const at = x.findIndex((c, i) => c !== y[i]);
  return at === -1 || at >= y.length ? x.length - y.length : x[at].codePointAt(0) - y[at].codePointAt(0);
}
// The words of the page (02a, 02b, 12b, 12e) for the machine values of
// the map data. The word of a part is in the map data (D204).

const OUTPUT_WORDS = {
  library: 'library',
  binary: 'binary',
  worker: 'Worker',
  'desktop-app': 'desktop app',
};

// Why files of an App are not on the map (19b, D203): one file, more.
const LEFT_OUT_WORDS = {
  tests: ['test', 'tests'],
  benchmarks: ['benchmark', 'benchmarks'],
  examples: ['example', 'examples'],
  stories: ['story', 'stories'],
  scripts: ['script', 'scripts'],
  helpers: ['helper', 'helpers'],
  configuration: ['configuration file', 'configuration files'],
  generated: ['generated file', 'generated files'],
  built: ['built file', 'built files'],
  types: ['file of types', 'files of types'],
  minified: ['minified file', 'minified files'],
  'third-party': ['third-party file', 'third-party files'],
};

// The quiet line of an App (D203): `Not on the map: 50 tests, 4 helpers.`
function leftOutLine(items) {
  const words = items.map((item) => {
    const [one, many] = LEFT_OUT_WORDS[item.reason] || [item.reason, item.reason];
    return plural(item.files, one, many);
  });
  return words.length > 0 ? `Not on the map: ${words.join(', ')}.` : null;
}

// The interface types of the entry points, in the order of their badges.
const INTERFACE_BADGES = [
  ['rest', 'REST'],
  ['mcp', 'MCP'],
  ['utcp', 'UTCP'],
  ['cli', 'CLI'],
  ['worker', 'Worker'],
  ['desktop', 'Desktop'],
];

// A fact whose word is its name, as `queue`, has no entry (D317).
const FACT_WORDS = {
  'database-name': 'database name',
  'bucket-name': 'bucket name',
  'queue-name': 'queue name',
  'class-name': 'class name',
  'defined-in': 'defined in',
  'script-name': 'script name',
  worker: 'Worker',
  'wrangler-file': 'Wrangler file',
  schema: 'engine set in',
  'default-of': 'engine by default (the environment can change it)',
  variable: 'variable that these files read',
  'variable-by-name': 'variable with its name',
  schedule: 'schedule (UTC)',
  'local-schedule': 'schedule',
  'vercel-file': 'vercel.json',
  'schedule-file': 'schedule file',
  'base-class': 'base class',
  'shown-at': 'shown at (approximate)',
  'served-at': 'served at',
  urls: 'URLs',
};

// What the code does not prove, for each role that is not code (21d,
// D283); not in the map data.
const IMPORTANT = 'How important it is for the people who use the app.';
const NOT_KNOWN = {
  outside: [
    'Whether a key of this service is set in production. The map reads the names of variables, never their values.',
    'Why the app needs this service, beyond what the descriptions of its users say.',
    'What the app does when this service fails or has no key, and which other service can do the same job.',
    'How important this service is for the people who use the app.',
  ],
  data: [
    'Where the data is kept in production, and whether these parts use one place or several.',
    'What data it keeps, beyond what the descriptions of its users say.',
    'What the app does when it is not available.',
    IMPORTANT,
  ],
  job: [
    'Whether this schedule runs in production. A deploy can change it.',
    'Why the app needs this job, beyond what the description of the part that it runs says.',
    'What happens when the job fails.',
    IMPORTANT,
  ],
};

// The line of a part with a fact `host` (22d, D308).
const NOT_KNOWN_HOST = 'Whether the code calls this address in production. The map found the address as a text in the code.';

const FOUND_WORDS = {
  'cargo-dependency': 'Cargo dependency',
  'go-import': 'Go import',
  'package-dependency': 'package dependency',
  'use-line': '`use` line',
  path: 'path in the code',
  'runs-route': 'a route runs it',
  'shows-page': 'shows a page',
};

// An app, or a part inside an app. The other roles show facts in place of
// a description (02a).
function isCode(part) {
  return part.role === 'app' || part.role === 'inside';
}

// A folder of files: its facts take the place of a description (D503).
function hasFiles(part) {
  return part.facts.some((fact) => fact.name === 'files');
}

// The path in the name of a folder.
const pathOf = (part) => part.name.replace(/.*?:/, '');

// Folders of files and routes need no description: they have facts.
function hasFacts(part) {
  return hasFiles(part) || part.facts.some((fact) => fact.name === 'urls');
}

// The outputs that the word does not say: a `Vite website` is a website,
// a program is a binary (D242).
function outputWords(part) {
  const said = part.word.toLowerCase();
  return part.outputs.map((output) => OUTPUT_WORDS[output] || output)
    .filter((word) => !said.includes(word.toLowerCase()) && !(word === 'binary' && said.includes('program')));
}

// The interface types, then `Page` (D33, D111); none that line 1 says
// (D242, D268).
function badgeWords(part) {
  const found = new Set(part.entryPoints.map((entry) => entry.interface));
  const said = new Set([part.word, ...outputWords(part)].join(' ').toLowerCase().split(/\s+/));
  const words = INTERFACE_BADGES.filter(([value, word]) => found.has(value) && !said.has(word.toLowerCase()))
    .map(([, word]) => word);
  if (part.pages.length > 0) words.push('Page');
  return words;
}

// `12 .svg` stays on one line.
function storeFacts(part) {
  return part.facts.map(({ name, value }) => [FACT_WORDS[name] || name, name === 'files' ? value.replace(/(\d) /g, '$1\u00a0') : value]);
}

// How a line was found (12e): each word of `found` of `direct` (14a, or
// null) once, then the parts inside, with what these read.
function foundWords(line, direct, reads = []) {
  const words = [];
  for (const item of [...(direct ? direct.found : []), ...reads]) {
    // These name their item (19d: "serves `web/dist`"; 21d: "runs
    // `scheduled`"; 22d: "address `api.nasa.gov`"); an association
    // only its call, on one line (D444).
    const named = { binding: 'binding', 'served-folder': 'serves', 'served-folder-above': 'serves', package: 'package', consumes: 'takes messages from', runs: 'runs', address: 'address', calls: 'calls', constant: 'constant', 'class-name': 'class', 'reads-folder': 'reads', 'includes-template': 'includes', 'loads-script': 'loads', 'uses-setting': 'uses a setting of', 'sends-mail': 'sends the e-mail' }[item.fact];
    const word = named
      ? (item.name === null ? named : item.fact === 'constant' && item.name.includes(' ')
        ? `\`${item.name.replace(' ', '\u00a0')}\`` : `${named} \`${item.name}\``)
      : FOUND_WORDS[item.fact] || item.fact;
    if (!words.includes(word)) words.push(word);
  }
  let text = words.join(', ');
  if (line.insideCount > 0) {
    const inside = line.insideCount === 1
      ? '1 relation of a part inside'
      : `${line.insideCount} relations of parts inside`;
    text = direct ? `${text}, and ${inside}` : [...words, inside].join(', ');
  }
  return text;
}
// The marks of the views (12c): the change data of the tool (07c), and
// the walk of 07d in the impact view. No DOM code.

// The change marks: the class, the sign and the word (12c, "The marks").
const CHANGE_MARKS = {
  new: { cls: 'm-new', word: '+ new' },
  changed: { cls: 'm-changed', word: '~ changed' },
  removed: { cls: 'm-removed', word: '− removed' },
  'may-be-affected': { cls: 'm-affected', word: '! may be affected' },
};
const CHANGED_INSIDE = '~ changed inside';
const NOT_UPDATED = 'description not updated';

// The keys of `counts` of the change view, in the order of the marks (12c,
// "The change view").
const SUMMARY = ['new', 'changed', 'removed', 'mayBeAffected'];
function countNode(counts, key, cls) {
  const mark = CHANGE_MARKS[key] || CHANGE_MARKS['may-be-affected'];
  return element('span', cls + mark.cls, mark.word.replace(' ', `${counts[key]} `));
}

// The impact marks (12c, "The impact view").
const USED_BY = '▲ used by';
const USES = '▼ uses';

// Null with no change data.
function readChange(data) {
  if (!data.change) return null;
  const parts = new Map(data.change.parts.map((item) => [item.part, item]));
  const levels = new Map(data.change.levels.map((item) => [item.open ?? '', item]));
  return {
    part: (name) => parts.get(name) || null,
    level: (open) => levels.get(open ?? '') || null,
    removedParts: data.change.removedParts,
  };
}

// { cls, word, stale }, or null.
function changeMark(change, levelChange, name) {
  const box = levelChange ? levelChange.boxes.find((item) => item.part === name) : null;
  if (!box || !CHANGE_MARKS[box.mark]) return null;
  const mark = { ...CHANGE_MARKS[box.mark], stale: false };
  const part = change.part(name);
  // A folder changes only inside (20a).
  if (box.mark === 'changed' && (part ? part.change !== 'changed' : name.startsWith('dir:'))) mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part && part.descriptionNotUpdated) mark.stale = true;
  return mark;
}

// The level where the open part is a box: of its parent, else up to
// level 1 (12c).
function levelAbove(name, parts, levels) {
  for (let up = name; up !== null;) {
    up = (parts.get(up) || { parent: null }).parent;
    const level = levels.get(up ?? '');
    if (level && level.places.boxes.some((place) => place.part === name)) return level;
  }
  return null;
}

// The marks of the change view on one level, with the mark of the box of
// the open part.
function changeMarks(change, level, parts, levels) {
  const boxes = new Map();
  const lines = new Map();
  const result = { boxes, lines, open: null };
  if (!change) return result;
  const here = change.level(level.data.open);
  for (const place of level.places.boxes) {
    const mark = changeMark(change, here, place.part);
    if (mark) boxes.set(place.part, mark);
  }
  for (const line of here ? here.lines : []) lines.set(lineKey(line.from, line.to), line.change);
  const open = level.data.open;
  if (open !== null) {
    const above = levelAbove(open, parts, levels);
    if (above) result.open = changeMark(change, change.level(above.data.open), open);
  }
  return result;
}

// The depth of each part that the lines reach from the seeds, forward
// (uses) or back (used by); without the seeds (07d).
function walkFrom(seeds, lines, forward) {
  const depth = new Map(seeds.map((name) => [name, 0]));
  let front = seeds;
  while (front.length > 0) {
    const next = [];
    const reached = new Set(front);
    for (const line of lines) {
      const [a, b] = forward ? [line.from, line.to] : [line.to, line.from];
      if (reached.has(a) && !depth.has(b)) {
        depth.set(b, depth.get(a) + 1);
        next.push(b);
      }
    }
    front = next;
  }
  for (const name of seeds) depth.delete(name);
  return depth;
}

// The marks of the impact view on one level (07d), or null; a mark is
// { uses, direct } (12c).
function impactMarks(level, selected) {
  const places = level.places;
  const now = places.boxes.filter((place) => !place.changeOnly);
  let seeds;
  if (selected !== null && selected === level.data.open) {
    seeds = insideBoxes(level).filter((place) => !place.changeOnly && (!places.request || place.band === 'code')).map((place) => place.part);
  } else if (now.some((place) => place.part === selected)) {
    seeds = [selected];
  } else {
    return null;
  }
  const lines = places.lines.filter((place) => !place.removed);
  const uses = walkFrom(seeds, lines, true);
  const usedBy = walkFrom(seeds, lines, false);
  const boxes = new Map();
  for (const [name, d] of uses) boxes.set(name, { uses: true, direct: d === 1 });
  for (const [name, d] of usedBy) {
    const other = boxes.get(name);
    // In both walks: the direct one, else "used by" (07d).
    if (other && other.direct && d > 1) continue;
    boxes.set(name, { uses: false, direct: d === 1 });
  }
  const own = new Set(seeds);
  const marks = new Map();
  for (const line of lines) {
    const both = (names) => names.has(line.from) && names.has(line.to);
    const from = own.has(line.from);
    const direct = from || own.has(line.to);
    if (!both(own) && (direct || both(usedBy) || both(uses))) marks.set(lineKey(line.from, line.to), { uses: direct ? from : !both(usedBy), direct });
  }
  return { seeds: own, boxes, lines: marks, usedBy: usedBy.size, uses: uses.size };
}

// The word of an impact mark on a box: `▲ used by · direct`.
function impactWord(mark) {
  return `${mark.uses ? USES : USED_BY} · ${mark.direct ? 'direct' : 'indirect'}`;
}

// The words of the compared point (13a, "The words"), from `compared` and
// `uncommitted` of the snapshot (14a).
function comparedWords(compared, uncommitted) {
  const short = compared.commit ? compared.commit.slice(0, 7) : '';
  const nothing = {
    'first-commit': 'HEAD is the first commit.',
    shallow: 'the parent of HEAD is not in this clone (a shallow clone).',
    'no-commit': 'the repository has no commit yet.',
  }[compared.case];
  if (nothing) return `Nothing to compare: ${nothing}`;
  const words = {
    look: `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`,
    parent: `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`,
    since: `Compared with ${short} (--since ${compared.since}).`,
  }[compared.case];
  if (!words) return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  return uncommitted ? words + ' The map of now includes changes that are not committed.' : words;
}

// The tooltip: the full commit and the time.
function comparedTitle(compared) {
  return [compared.commit, compared.time].filter(Boolean).join(' · ');
}
// The data inside the page (12a, "The data inside the page"): the
// snapshot in its block, and the page of an error when it cannot be read.

// The versions of the documents that this view knows (14a).
const SNAPSHOT_VERSION = 12;
const MAP_FORMAT = 9;

// The view knows `snapshot` and `now.format` (14a, "The encoding"; 14e,
// step 5).
function knownSnapshot(data) {
  return Boolean(data && data.snapshot === SNAPSHOT_VERSION && data.now && data.now.format === MAP_FORMAT);
}

// The text of the snapshot, which `Share` sends: the block, or its text
// after a Save (29c). The content policy refuses a write into the block.
let savedData = null;
function dataText() {
  return savedData || byId('ikarita-data').textContent;
}

// Null when the block cannot be parsed or has a version that this view
// does not know.
function readData() {
  const block = byId('ikarita-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch (error) {
    return null;
  }
}

// The page of an error (12a): the message fills the stage.
function showError(message) {
  byId('main').classList.remove('no-aside');
  byId('aside').hidden = false;
  byId('note').hidden = true;
  // The attribute, not the property: an SVG element has no `hidden`.
  for (const id of ['map', 'facts', 'size', 'parts', 'path', 'views', 'share']) {
    byId(id).setAttribute('hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  box.setAttribute('role', 'alert');
  byId('stage').appendChild(box);
}

// The map, or the page of an error. Each page but a shared link has a
// data block, also the live map of the site (16a).
function startData() {
  const data = readData();
  if (data === null) showError('The data in this page cannot be read. Run "ikarita open" again.');
  else startMap(data);
}
// The layout of a locked snapshot and its stream (14d), for the lock of
// `sendshare.js` and the unlock of `unlock.js`. The page of `open --out`
// has neither (D335).

// The magic and version of the layout: `IKS1`, also the additional
// authenticated data.
const LOCK_MAGIC = [0x49, 0x4b, 0x53, 0x31];
// The magic and the nonce; the largest plain text, 32 MiB.
const LOCK_HEADER = 16;
const LOCK_LARGEST_PLAIN = 33554432;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

// The route of the locked bytes of a share (14b).
const SHARES_ROUTE = '/api/v1/shares/';

function lockFailure() {
  return new Error('wrong-key');
}

// `wrong-key` over `largest` bytes (14d).
async function throughStream(stream, input, largest) {
  const writer = stream.writable.getWriter();
  // A damaged input makes the write and the close fail; the read below
  // gives that failure.
  writer.write(input).catch(() => {});
  writer.close().catch(() => {});
  const reader = stream.readable.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > largest) {
      reader.cancel().catch(() => {});
      throw lockFailure();
    }
    chunks.push(value);
  }
  const output = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    output.set(chunk, at);
    at += chunk.length;
  }
  return output;
}
// The unlock of a shared snapshot (14d, steps 1 to 4), only in the view
// of the share service (D335). Each failure is `wrong-key` (14e): a wrong
// key and damaged data look the same. The layout is in `lock.js`.

// The smallest valid locked item: the magic and the nonce, no ciphertext.
const LOCK_SMALLEST = 32;

// True when the browser has each feature of the unlock (14d);
// `crypto.subtle` needs a secure context.
function lockFeatures() {
  try {
    const subtle = globalThis.crypto && globalThis.crypto.subtle;
    if (!subtle || typeof subtle.importKey !== 'function' || typeof subtle.decrypt !== 'function') return false;
    if (typeof DecompressionStream !== 'function' || typeof TextDecoder !== 'function') return false;
    // An older browser throws for a format that it does not know.
    new DecompressionStream('deflate-raw');
    return true;
  } catch (error) {
    return false;
  }
}

// The bytes of base64url with no padding (RFC 4648, 5), or null; the
// unused last bits must be zero (14d).
function base64urlBytes(text) {
  if (typeof text !== 'string' || !/^[A-Za-z0-9_-]*$/.test(text) || text.length % 4 === 1) return null;
  const bytes = new Uint8Array(Math.floor((text.length * 6) / 8));
  let value = 0;
  let bits = 0;
  let at = 0;
  for (const c of text) {
    value = (value << 6) | BASE64URL.indexOf(c);
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      bytes[at] = (value >> bits) & 0xff;
      at += 1;
      value &= (1 << bits) - 1;
    }
  }
  return value === 0 ? bytes : null;
}

// The key of a link: 43 characters of base64url, 32 bytes (14a), or null.
function keyFromText(text) {
  if (typeof text !== 'string' || text.length !== 43) return null;
  return base64urlBytes(text);
}

// Decompresses raw DEFLATE with `DecompressionStream("deflate-raw")`, and
// stops when the output becomes larger than 32 MiB (14d, step 4).
function inflateRaw(compressed) {
  return throughStream(new DecompressionStream('deflate-raw'), compressed, LOCK_LARGEST_PLAIN);
}

// The plain text of locked bytes with a key of 32 bytes (both
// `Uint8Array`): the steps 1 to 4 of the view (14d). Throws `wrong-key`.
async function unlock(locked, key) {
  if (!(locked instanceof Uint8Array) || locked.length < LOCK_SMALLEST) throw lockFailure();
  if (LOCK_MAGIC.some((byte, at) => locked[at] !== byte)) throw lockFailure();
  try {
    const aesKey = await crypto.subtle.importKey('raw', key, 'AES-GCM', false, ['decrypt']);
    const compressed = await crypto.subtle.decrypt({
      name: 'AES-GCM',
      iv: locked.slice(LOCK_MAGIC.length, LOCK_HEADER),
      additionalData: locked.slice(0, LOCK_MAGIC.length),
      tagLength: 128,
    }, aesKey, locked.slice(LOCK_HEADER));
    return await inflateRaw(new Uint8Array(compressed));
  } catch (error) {
    throw lockFailure();
  }
}
// The shape of each role (12b; D29, D98, D204): a path and its extra
// line. The second form has cut corners (D215).

function roundedRectangle(w, h, r) {
  return `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}`
    + `H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
}

// { path, extra } of a part; `extra` is null for a shape with no extra
// line.
function shapeOf(part, w, h) {
  const cut = part.form === 'cut';
  switch (part.role) {
    case 'app':
      if (cut) return { path: `M12 0H${w - 12}L${w} 12V${h - 12}L${w - 12} ${h}H12L0 ${h - 12}V12Z`, extra: null };
      return { path: roundedRectangle(w, h, 11), extra: null };
    case 'inside':
      if (cut) return { path: `M0 0H${w - 15}L${w} 15V${h}H0Z`, extra: `M${w - 15} 0V15H${w}` };
      return { path: roundedRectangle(w, h, 2.5), extra: null };
    case 'outside':
      return { path: `M12 0H${w}L${w - 12} ${h}H0Z`, extra: null };
    case 'job':
      return { path: `M0 0H${w - 12}L${w} ${h / 2}L${w - 12} ${h}H0Z`, extra: null };
    default: {
      const r = h < 70 ? 5 : 8;
      return {
        path: `M0 ${r}A${w / 2} ${r} 0 0 1 ${w} ${r}V${h - r}A${w / 2} ${r} 0 0 1 0 ${h - r}Z`,
        extra: `M0 ${r}A${w / 2} ${r} 0 0 0 ${w} ${r}`,
      };
    }
  }
}

// The icon of a part in the tree, 14 × 11 px: the shapes of the boxes,
// small (12d).
function partIcon(part) {
  const key = part.form === 'cut' ? `${part.role}-cut` : part.role;
  const paths = {
    app: [roundedRectangle(14, 11, 3.2)],
    inside: [roundedRectangle(14, 11, 0.6)],
    'app-cut': ['M3 0H11L14 3V8L11 11H3L0 8V3Z'],
    'inside-cut': ['M0 0H10L14 4V11H0Z', 'M10 0V4H14'],
    outside: ['M4 0H14L10 11H0Z'],
    job: ['M0 0H9.5L14 5.5L9.5 11H0Z'],
  }[key] || ['M0 2.4A7 2.4 0 0 1 14 2.4V8.6A7 2.4 0 0 1 0 8.6Z', 'M0 2.4A7 2.4 0 0 0 14 2.4'];
  return svgElement('svg', { class: 'icon', width: 14, height: 11, 'aria-hidden': 'true' },
    paths.map((d, at) => svgElement('path', at ? { class: 'extra', d } : { d })));
}

// The sign and the name of an outside service and a job (D216), and the
// sign of a folder (20b).
const ROLE_SIGNS = {
  outside: ['outside service', ['M4.5 1.5H1V10H9.5V6.5', 'M6.5 1H10V4.5', 'M10 1L5 6']],
  job: ['job', ['M5.5 1A4.5 4.5 0 0 1 5.5 10A4.5 4.5 0 0 1 5.5 1Z', 'M5.5 3V5.5L7.5 7']],
  folder: [null, ['M0.5 1.5H4L5.5 3H10.5V9.5H0.5Z']],
};

function kindNodes(part) {
  const word = element('span', 'kind', part.word);
  const sign = ROLE_SIGNS[part.role];
  return sign ? [roleSign(part.role, sign[0]), word] : [word];
}

function roleSign(role, name) {
  const look = name ? { role: 'img', 'aria-label': name } : { 'aria-hidden': 'true' };
  return svgElement('svg', { class: 'role-sign', width: 11, height: 11, ...look },
    [name && svgElement('title', {}, name), ROLE_SIGNS[role][1].map((d) => svgElement('path', { d }))]);
}

// The name of a part for a title and for a screen reader: its word and its
// label, and the name of its role when it has a sign.
function partName(part) {
  const sign = ROLE_SIGNS[part.role];
  return `${part.word} ${part.label}${sign && sign[0] ? `, ${sign[0]}` : ''}`;
}

// The arrow head: a triangle with its tip at the arrow point (12b).
function arrowHead(arrow) {
  const { x, y, direction } = arrow;
  if (direction === 'down') return `M${x} ${y}l-4.2 -7.5h8.4Z`;
  if (direction === 'up') return `M${x} ${y}l-4.2 7.5h8.4Z`;
  return `M${x} ${y}l${direction === 'left' ? '' : '-'}7.5 -4.2v8.4Z`;
}
// A place in the code and its link, the text of a doc comment, and the
// age of a description (12e, 13b).

// The one form of a base address that makes a link (12e).
const CODE_BASE = /^https:\/\/github\.com\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\/blob\/[0-9a-f]{40}\/$/;

// Each UTF-8 byte of a text that does not match `keep` as `%XX`.
function percent(text, keep) {
  let out = '';
  for (const byte of new TextEncoder().encode(text)) {
    const c = String.fromCharCode(byte);
    out += keep.test(c) ? c : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }
  return out;
}

// A base of another form is null.
function readLinks(data) {
  const links = data.codeLinks || {};
  const base = (text) => (CODE_BASE.test(text) ? text : null);
  return { now: base(links.now), before: base(links.before), notCommitted: new Set(links.notCommitted || []) };
}

// `<path>:<line>` or `<path>`, a link only to that exact place; `before`
// has no test of `notCommitted` (D146). A folder ends with `/` (28a).
function placeNode(links, place, before) {
  const text = breakable(place.line === null ? place.path : `${place.path}:${place.line}`);
  const base = before ? links.before : links.now;
  const folder = place.path.endsWith('/');
  if (base === null || (!before && (links.notCommitted.has(place.path) || (folder && [...links.notCommitted].some((file) => file.startsWith(place.path)))))) return element('span', 'place', text);
  const path = place.path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/');
  const href = `${folder ? base.replace('/blob/', '/tree/') : base}${path}${place.line === null ? '' : `#L${place.line}`}`;
  return element('a', 'place link', text, { href, target: '_blank', rel: 'noopener noreferrer' });
}

// A doc comment as plain text: paragraphs, blocks of ``` or ~~~, and
// code between backticks. No other markdown.
function docText(text) {
  const blocks = [];
  let lines = [];
  let fence = null;
  const close = () => {
    if (fence) blocks.push(element('pre', 'block', fence.join('\n')));
    else if (lines.length > 0) blocks.push(element('p', 'doc', withCode(lines.join(' '))));
    lines = [];
  };
  for (const line of String(text).split('\n')) {
    if (/^\s*(```|~~~)/.test(line)) {
      close();
      fence = fence ? null : [];
    } else if (fence) fence.push(line);
    else if (line.trim() === '') close();
    else lines.push(line.trim());
  }
  close();
  return blocks;
}

// The quiet line of a text of the description file (29a, "Old text"). The
// form `human:` of the file is not for a reader. The commit is a link when
// the places in the code are links.
function writtenLine({ by, at, commit, codeChanged }, links) {
  const words = [by && ` by ${by.replace(/^human:/, '').replace(/^(human)?$/, 'a person')}`, at && ` on ${at.slice(0, 10)}`].filter(Boolean);
  if (commit) {
    const short = commit.slice(0, 7);
    words.push(`${words.length > 0 ? ',' : ''} for commit `, links.now && commit.length === 40
      ? element('a', 'place link', short, { href: links.now.replace(/blob\/.*/, `commit/${commit}`), title: commit, target: '_blank', rel: 'noopener noreferrer' })
      : element('span', null, short, { title: commit }));
  }
  return element('p', 'age', [words.length > 0 && ['Written', words, '.'], codeChanged && ' The code changed after this text.']);
}

// The age of a description (13b), or null.
function ageWords(age) {
  if (!age) return null;
  if (age.state === 'not-committed') return 'Description changed, not committed.';
  if (age.state !== 'committed') return 'The age of the description is not known.';
  const commit = `commit ${age.commit.slice(0, 7)}`;
  const count = age.after === 0 ? 'No commit changed' : plural(age.after, 'commit changed', 'commits changed');
  const when = age.oldest ? `on or before ${age.time.slice(0, 10)} (${commit}, the oldest commit in this clone)`
    : `on ${age.time.slice(0, 10)} (${commit})`;
  return `Description last changed ${when}. ${count} this part after that.`;
}
// The position (12f) as text after `#`: its read, its canonical text,
// and the history.

const VIEWS = ['structure', 'change', 'impact'];

// Decodes each `%XX`, never `+` to a space; null for bytes that are not
// UTF-8.
function decodeValue(text) {
  const bytes = text.split(/(%[0-9A-Fa-f]{2})/).flatMap((piece, at) => (at % 2
    ? [parseInt(piece.slice(1), 16)] : [...new TextEncoder().encode(piece)]));
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes));
  } catch (error) {
    return null;
  }
}

// The first item of each key: unknown keys (also `k` of a shared page),
// items with no `=` and repeats are ignored.
function readText(text) {
  const found = {};
  for (const item of text === '' ? [] : text.split('&')) {
    const at = item.indexOf('=');
    const key = item.slice(0, at);
    if (at < 0 || !['view', 'open', 'sel'].includes(key) || key in found) continue;
    const value = decodeValue(item.slice(at + 1));
    found[key] = { value, shown: value === null ? item.slice(at + 1) : value };
  }
  return found;
}

// The keys in the order `view`, `open`, `sel`, each left out at its
// default; `open=` is level 1 when home has an open part.
function canonical(position, homeOpen) {
  const value = (name) => percent(name, /[A-Za-z0-9\-._~:/@]/);
  return [
    position.view !== 'structure' && `view=${position.view}`,
    position.open !== homeOpen && `open=${position.open === null ? '' : value(position.open)}`,
    position.sel !== null && `sel=${value(position.sel)}`,
  ].filter(Boolean).join('&');
}

// "From a position to what the page shows" (12f).
function resolvePosition(found, map) {
  const notices = [];
  const absent = (item) => `The position names a part that is not on this map: ${item.shown}.`;
  let view = 'structure';
  if (found.view && VIEWS.includes(found.view.value)) view = found.view.value;
  else if (found.view) notices.push(`The position names a view that does not exist: ${found.view.shown}.`);
  let open = map.homeOpen;
  let sel = null;
  const name = found.open ? found.open.value : undefined;
  if (name === '') open = null;
  else if (name !== undefined && map.isRemoved(name)) {
    ({ open } = map.removedPlace(name));
    if (view === 'change') sel = map.removedPlace(name).box;
    else notices.push(`The position names a part that was removed: ${name}. The page shows the place that contained it.`);
  } else if (name !== undefined && !map.isPart(name)) {
    notices.push(`${absent(found.open)} The page shows home.`);
    return { position: { view: 'structure', open: map.homeOpen, sel: null }, notices };
  } else if (name !== undefined && !map.hasLevel(name)) {
    open = map.levelOf(name);
    sel = name;
  } else if (name !== undefined) open = name;
  const chosen = found.sel && (name === undefined || name === '' || (map.isPart(name) && map.hasLevel(name)))
    ? found.sel.value : undefined;
  if (chosen === null || (chosen !== undefined && !map.isPart(chosen) && !map.isRemoved(chosen))) {
    notices.push(absent(found.sel));
  } else if (chosen !== undefined) {
    // An old link: a part of level 1 that is now in a folder shows on the
    // picture of its folder, with no notice (20a, D256).
    if ((name === undefined || map.inFolder(open, chosen)) && !map.onLevel(open, chosen, view)) {
      open = map.isRemoved(chosen) ? map.removedPlace(chosen).open : map.levelOf(chosen);
    }
    if (map.onLevel(open, chosen, view)) sel = chosen;
    else notices.push(`The position names a part that is not in this picture: ${chosen}.`);
  }
  return { position: { view, open, sel }, notices };
}

// `k=<key>` of a shared page, always first after `#` (12f, "The address
// and the history"); '' in the other modes.
let addressKey = '';

function keepAddressKey(keyText) {
  addressKey = `k=${keyText}`;
}

// After the first `#`, without `k=<key>`; null with no `#`.
function addressText() {
  const href = window.location.href;
  if (!href.includes('#')) return null;
  const text = href.slice(href.indexOf('#') + 1);
  if (addressKey === '' || (text !== addressKey && !text.startsWith(`${addressKey}&`))) return text;
  return text.slice(addressKey.length + 1);
}

// In a shared page, `k=<key>` first, then `&` and the position.
function addressOf(text) {
  if (addressKey === '') return text;
  return text === '' ? addressKey : `${addressKey}&${text}`;
}

function fullAddress(text) {
  return `${window.location.href.split('#')[0]}#${addressOf(text)}`;
}

// True when the page is in a frame (12b); the `try` keeps it safe.
function inFrame() {
  try {
    return window.self !== window.top;
  } catch (error) {
    return true;
  }
}

// In a frame home has no `#`: an empty fragment scrolls the page around
// the frame (D169).
function writeAddress(text, push) {
  const href = window.location.href;
  const write = (address) => window.history[push ? 'pushState' : 'replaceState'](null, '', address);
  if (addressOf(text) === '' && inFrame()) {
    if (href.includes('#')) write(href.split('#')[0]);
    return;
  }
  if (href.includes('#') && href.slice(href.indexOf('#') + 1) === addressOf(text)) return;
  write(fullAddress(text));
}
// The one package on the box of a service or a data store (D442, D443).

// The manifests of the reader of each kind of App.
const MANIFESTS = { ruby: /(^|\/)(Gemfile|[^/]+\.gemspec)$/, js: /(^|\/)package\.json$/, go: /(^|\/)go\.mod$/, crate: /(^|\/)Cargo\.toml$/ };

// For each part, the readers of the Apps that use it, most Apps first.
function userReaders(parts, relations) {
  const counts = new Map();
  for (const { from, to } of relations) {
    let part = parts.get(from);
    let reader;
    for (; part && !reader; part = parts.get(part.parent)) {
      const kind = part.name.split(':')[0];
      if (part.role === 'app' || kind.endsWith('-app')) reader = kind.split('-')[0];
    }
    if (!MANIFESTS[reader]) continue;
    const own = counts.get(to) || new Map();
    counts.set(to, own.set(reader, (own.get(reader) || 0) + 1));
  }
  return new Map([...counts].map(([name, own]) => [name, [...own].sort((a, b) => b[1] - a[1]).map(([reader]) => reader)]));
}

// No version; first a package of the reader of the Apps that use the
// part. The name is whole; ` in <manifest>` goes when the line does not
// fit. A character is 6.6 px (the widest font).
function packageWords(part, width, lines, readers) {
  const packages = part.facts.filter((fact) => fact.name === 'package');
  const manifest = (fact) => fact.value.split(' in ').pop();
  const fact = (readers || []).map((reader) => packages.find((own) => MANIFESTS[reader].test(manifest(own)))).find(Boolean) || packages[0];
  if (!fact) return null;
  const room = Math.floor(width / 6.6);
  const name = fact.value.split(' ')[0];
  let [count, used] = [1, 0];
  for (const size of [7, name.length + 1, 2, manifest(fact).length]) {
    const end = used && used + 1 + size;
    if (used && end <= room) used = end;
    else {
      count += (used ? 1 : 0) + Math.ceil(size / room) - 1;
      used = size - (Math.ceil(size / room) - 1) * room;
    }
  }
  const tail = fact.value.includes(' in ') && count <= lines ? ` in ${manifest(fact)}` : '';
  return ['package ', element('code', name.length < room ? 'whole' : null, name), tail];
}
// The box of a part (12b): its group, shape, text and title.

// Hidden with no mark: first on line 1, or under the description
// ("description not updated") (12c).
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// A label wider than its box has two lines, and the description one
// (D432): 8.4 px for each character, more than the 8.1 px of the font,
// so a label never gets cut.
const LABEL_CHAR = 8.4;

// The two lines of a long label: a break only after `_`, `-`, `/` or a
// space, or before the last `.`; a line that is still too long ends with
// `…` (D450).
function labelLines(label, room) {
  const pieces = label.split(/(?<=[_\-/ ])|(?=\.[^.]*$)/);
  let one = pieces.shift();
  while (pieces.length > 0 && (one + pieces[0]).length * LABEL_CHAR <= room) one += pieces.shift();
  return [one, pieces.join('')].map((line) => element('span', null, line));
}

// The kind word and chips, the label, the description or the facts, and
// the badges.
function levelText(part, ending, width, readers) {
  const wraps = part.label.length * LABEL_CHAR > width - 22;
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    wraps ? element('div', 'label wraps', labelLines(part.label, width - 22)) : element('div', 'label', part.label),
  ];
  if (part.line) {
    lines.push(element('div', 'summary', withCode(part.line)));
  } else if (part.description) {
    lines.push(element('div', 'summary', withCode(part.description.summary)));
  } else if (!isCode(part) || hasFacts(part)) {
    lines.push(element('div', 'summary', boxFacts(part, width, wraps ? 1 : 2, readers)));
  } else {
    lines.push(element('div', 'summary none', 'no description yet'));
  }
  if (!isCode(part)) return lines;
  lines.push(markWord('stale-word'));
  lines.push(element('div', 'l4', [
    element('span', 'badges', badgeWords(part).map((word) => element('span', 'badge', word))),
    ending,
  ]));
  return lines;
}

// One package (D438), or the first fact of a data store or a folder, with
// no word when it does not fit (D442), or each fact. An outside service has
// 17 px padding on each side.
function boxFacts(part, width, lines, readers) {
  const room = width - (part.role === 'outside' ? 34 : 22);
  const chosen = part.chosen && chooser(part);
  if (chosen) return ['chosen in ', element('code', null, chosen)];
  const words = packageWords(part, room, lines, readers);
  if (words) return words;
  const facts = storeFacts(part);
  if ((part.role === 'data' || hasFiles(part)) && facts.length > 0) {
    let [word, value] = facts[0];
    // Two groups of files; the card has all (D503).
    const [one, two, ...rest] = value.split(', ');
    if (hasFiles(part) && rest.length > 0) value = `${one}, ${two}, ${rest.reduce((sum, item) => sum + parseInt(item, 10), 0)}\u00a0other`;
    return [(word.length + value.length + 2) * 6.6 > room * lines ? '' : `${word} `, element('code', null, value)];
  }
  return facts.flatMap(([word, value], index) => [index > 0 ? ' · ' : '', `${word} `, element('code', null, value)]);
}

// The kind word, then the label with the chip `outside`. The box is wide
// enough for both lines (D435).
function outsideText(part) {
  return [
    element('div', 'l1', [markWord('mark-word'), kindNodes(part)]),
    element('div', 'l2', [
      element('span', 'label', part.label),
      element('span', 'chip outside-word', 'outside'),
    ]),
    markWord('stale-word'),
  ];
}

function insideButton(count, open) {
  // Not a stop of Tab: the box is the stop (12f).
  const button = actionButton('inside', [`${count} inside`, element('span', 'sign', '›')], (event) => {
    event.stopPropagation();
    open();
  }, { tabindex: -1, title: 'Open: show the parts inside' });
  button.addEventListener('dblclick', (event) => event.stopPropagation());
  return button;
}

function boxAttributes(place, cls, label, name) {
  return {
    class: cls, transform: `translate(${place.x} ${place.y})`, role: 'button', tabindex: 0,
    'aria-pressed': 'false', 'aria-label': label, 'data-label': label, 'data-part': name,
  };
}

// `look` is { outside, insideCount, open, readers }: `readers` are the
// readers of the Apps that use the part (D443).
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  const label = partName(part);
  const group = svgElement('g', boxAttributes(place, classes.join(' '), label, part.name));
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  const ending = look.insideCount > 0 ? insideButton(look.insideCount, look.open) : null;
  group.appendChild(placedText(place, '', look.outside ? outsideText(part) : levelText(part, ending, w, look.readers)));
  group.appendChild(svgElement('title', {}, partName(part)));
  return group;
}
// The folder box and the section `Inside` of its card (20b, D255). The
// page gives a folder the role `folder`; it has no description (D52).

// The counts of a folder in the change view (20a): each one that is not
// 0, with its sign and its colour.
function insideCounts(counts) {
  return SUMMARY.slice(0, 3).filter((key) => counts[key] > 0).map((key) => [countNode(counts, key, ''), ' · ']);
}

// `look` is { insideCount, open, items (the labels), counts (or null) }.
function folderGroup(place, part, look) {
  const { width: w } = place;
  const label = `folder ${part.label}, ${look.insideCount} inside`;
  return svgElement('g', boxAttributes(place, 'box folder', label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(w, place.height, 2.5) }),
    svgElement('path', { class: 'shape-extra', d: `M0 10H${0.36 * w}L${0.36 * w + 10} 0` }),
    placedText(place, '', [
      element('div', 'l1', [markWord('mark-word'), kindNodes(part)]),
      element('div', 'label', part.label),
      element('div', 'summary', [look.counts && insideCounts(look.counts), look.items]),
      markWord('stale-word'),
      element('div', 'l4', [element('span', 'badges'), insideButton(look.insideCount, look.open)]),
    ]),
    svgElement('title', {}, `folder ${part.label}`),
  ]);
}

// `Inside` of a folder: each item as a link, by label, and the relations
// between them.
function insideSection(part, world) {
  const items = part.folder.items.map((name) => world.parts.get(name)).sort((a, b) => codeOrder(a.label, b.label));
  const count = part.folder.relations;
  return section('inside-items', 'Inside', items.length, [
    element('ul', 'inside-list', items.map((item) => element('li', null, partLink(item, 'inside-part', world.show)))),
    count > 0 && element('p', 'inside-relations', `${plural(count, 'relation', 'relations')} between the parts inside.`),
  ]);
}
// The picture of an App that follows a request (33a), with the quiet boxes
// of the other top folders. The places are of the tool (D91).

// The heights that the places do not repeat: a row, a quiet box.
const ROW_HEIGHT = 24;
const QUIET_HEIGHT = 42;

// The outline of a folder or a file, 14 × 11 px, as in the list.
function pathIcon(folder) {
  const paths = folder ? ['M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z', 'M0.5 4H13.5'] : ['M2.5 0.5H8L11.5 4V10.5H2.5Z'];
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' }, paths.map((d) => svgElement('path', { d })));
}

// A name with a quiet final `/`, after its icon.
function pathName(name, cls) {
  const folder = name.endsWith('/');
  return [pathIcon(folder), element('span', cls, folder ? [name.slice(0, -1), element('span', 'slash', '/')] : name, { title: name })];
}

// An open folder, or a small item. `look` is the one of `boxGroup`.
function itemGroup(place, part, look) {
  const frame = place.look === 'frame';
  const quiet = place.height === QUIET_HEIGHT;
  const label = partName(part);
  const words = [markWord('mark-word'), markWord('stale-word')];
  const end = frame ? look.insideCount > 0 && insideButton(look.insideCount, look.open)
    : place.text && element('span', 'item-text', withCode(place.text));
  return svgElement('g', boxAttributes(place, `box item ${frame ? 'open-folder' : 'small'}${quiet ? ' quiet-box' : ''}`, label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, frame ? 8 : 2.5) }),
    placedText({ width: place.width, height: frame ? 40 : place.height }, '', [pathName(place.name, 'label'), words, end]),
    svgElement('title', {}, label),
  ]);
}

// A quiet box (D759): the name and the reason of its row in the list, or
// how much is inside (D773).
function quietGroup(place, part, node) {
  return itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: place.inside || node.why }, part, {});
}

// The quiet boxes of a level; one that is a part of another picture keeps
// the name of the part.
function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y, inside]) => ({ part: model.nodes.get(model.paths.get(path)).key, x, y, width, inside }));
}

// A row of a frame; a click on `+N more` opens the folder.
function rowNode(row, open) {
  const content = row.more ? actionButton('more-row', row.text, () => open(row.part))
    : element('div', 'frame-row', [pathName(row.text, 'row-name'), row.note && element('span', 'item-text', row.note)]);
  return svgElement('foreignObject', { x: row.x, y: row.y, width: row.width, height: ROW_HEIGHT }, content);
}

function wordNode(word) {
  return svgElement('text', { class: 'line-word', x: word.x, y: word.y }, word.text);
}

// The line of the request into the way in.
function requestNode({ path, arrow, word }) {
  return svgElement('g', { class: 'request' }, [
    svgElement('path', { class: 'path', d: path }),
    svgElement('path', { class: 'head', d: arrowHead(arrow) }),
    wordNode(word),
  ]);
}

// A folder as a part of the page (20a).
function folderPart(name, label, parent, path, more) {
  return [name, {
    name, role: 'folder', word: 'folder', label, parent, ...more,
    facts: [], outputs: [], tags: [], entryPoints: [], pages: [], code: { path, line: null },
  }];
}

// The quiet folders, each with its row of the list.
function quietParts(levels, model) {
  const { nodes } = model;
  return levels.flatMap((level) => quietPlaces(level.places, model).filter(({ part }) => !nodes.get(part).part)
    .map(({ part }) => folderPart(part, nodes.get(part).label, level.open, `${part.slice(4)}/`, { quiet: nodes.get(part) })));
}

// The change mark of a quiet box: its own sign, or one below it (12c).
function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return { ...CHANGE_MARKS[own], stale: false };
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE, stale: false } : null;
}
// The drawing of one level (12b) from the places of the tool: the page
// calculates no place and no route (D91).

function lineKey(from, to) {
  return `${from}\n${to}`;
}

// `direct` of a line is its index in `now.relations`, or null (14a).
function directOf(line, relations) {
  return line && line.direct !== null ? relations[line.direct] : null;
}

// The folders at or inside `to` that the parts inside `from` read (28a).
function folderReads(from, to, parts, relations) {
  const inside = (name, holder) => name === holder || partsAbove(parts.get(name), parts).some((up) => up.name === holder);
  return relations.flatMap((item) => item.found.filter((found) => found.fact === 'reads-folder' && inside(item.from, from) && inside(item.to, to)));
}

function lineGroup(place, line, parts, relations) {
  const from = parts.get(place.from);
  const to = parts.get(place.to);
  const exact = line ? line.exact : true;
  let title = `${from ? from.label : place.from} uses ${to ? to.label : place.to}`;
  if (place.removed) {
    title += ' — removed';
  } else {
    title += ` — ${exact ? 'exact' : 'approximate'}`;
    const how = line ? foundWords(line, directOf(line, relations), folderReads(place.from, place.to, parts, relations)).split('`').join('') : '';
    if (how) title += `, ${how}`;
  }
  return svgElement('g', {
    class: `line${exact ? '' : ' approximate'}${place.quiet ? ' quiet-line' : ''}`,
    'data-from': place.from,
    'data-to': place.to,
  }, [
    svgElement('title', {}, title),
    svgElement('path', { class: 'hit', d: place.path }),
    svgElement('path', { class: 'path', d: place.path }),
    svgElement('path', { class: 'head', d: arrowHead(place.arrow) }),
  ]);
}

const insideBoxes = (level) => level.places.boxes.filter((place) => !place.band.endsWith('level'));

// `<n> inside ›`: the parts of now of its level, or the inside boxes that
// the change view shows (12b).
function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all || inner.places.request) return inner.data.facts.parts;
  return insideBoxes(inner).length;
}

// The folder that is the only content of a part, or null (D243): a click
// that opens the part goes through it.
function onlyFolder(name, levels, parts, all) {
  const inner = levels.get(name);
  const inside = inner ? insideBoxes(inner).filter((place) => all || !place.changeOnly) : [];
  const part = inside.length === 1 ? parts.get(inside[0].part) : null;
  return part && part.word === 'folder' && levels.has(part.name) ? part.name : null;
}

// The frame of a view: `frame.height` in the change view, else
// `frame.heightNow`.
function frameOf(places, all) {
  const frame = places.frame;
  if (!frame) return null;
  return { x: frame.x, y: frame.y, width: frame.width, height: all ? frame.height : frame.heightNow };
}

// Outside the change view, the places of now with their changes (D271).
function placesOf({ places }, all) {
  const now = !all && places.now;
  // The picture of a request has all its places of now (33b).
  if (now && now.boxes) return { ...places, ...now };
  return now ? {
    ...places, ...now,
    boxes: places.boxes.filter((b) => !b.changeOnly).map((b) => ({ ...b, y: now.y[b.part] ?? b.y })),
    lines: places.lines.map((line, at) => ({ ...line, ...now.lines[at] })),
  } : places;
}

// Only the change view fits the room of its removed boxes (D171).
function pictureOf(places, all) {
  if (all) return { width: places.width, height: places.height };
  const extent = (only) => {
    const rects = [...places.path.map((item) => ({ ...item, height: PATH_HEIGHT })), ...places.boxes.filter((place) => !only || !place.changeOnly)];
    const frame = frameOf(places, !only);
    if (frame) rects.push(frame);
    return {
      right: Math.max(0, ...rects.map((rect) => rect.x + rect.width)),
      bottom: Math.max(0, ...rects.map((rect) => rect.y + rect.height)),
    };
  };
  const whole = extent(false);
  const now = extent(true);
  return {
    width: places.width - Math.max(0, whole.right - now.right),
    height: places.height - Math.max(0, whole.bottom - now.bottom),
  };
}

function placedText(place, cls, content) {
  const text = element('div', `text ${cls}`, content);
  text.style.width = `${place.width}px`;
  text.style.height = `${place.height}px`;
  return svgElement('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }, text);
}

// The height of a path box (20b).
const PATH_HEIGHT = 34;

// The repository, the label of a folder with its `/`, or the label of a
// part (20b, D267). An App of the root folder with the name of the
// repository and its own step shows its kind word (D436).
function pathLabel(item, parts, repository) {
  if (item.name === null) return repository;
  const part = parts.get(item.name);
  return item.name.endsWith(':.') && part.label === repository ? `${part.word} ${part.label}` : part.label;
}

// The frame, its head and the path boxes with the line "contains" (20b);
// a path box goes to its picture (D94).
function pathGroup(places, all, open, go, texts) {
  const frame = frameOf(places, all);
  const head = places.head;
  const at = head.text.lastIndexOf(' · ');
  const nodes = [
    svgElement('rect', { class: 'frame', rx: 14, ...frame }),
    svgElement('path', { class: 'contains', d: places.contains }),
    svgElement('g', { class: 'frame-head', 'data-at': `${head.x} ${head.y} ${frame ? frame.x + frame.width - head.width : 0}`, transform: `translate(${head.x} ${head.y})` },
      placedText(head, '', [head.text.slice(0, at), element('span', 'quiet', head.text.slice(at))])),
  ];
  places.path.forEach((item, index) => {
    const last = index === places.path.length - 1;
    const next = places.path[index + 1];
    const middle = item.y + PATH_HEIGHT / 2;
    const text = texts[index];
    if (next) nodes.push(svgElement('path', { class: 'contains', d: `M${item.x + item.width} ${middle}H${next.x}` }));
    let attributes = { class: 'path-box', transform: `translate(${item.x} ${item.y})` };
    if (last && open !== null) attributes = boxAttributes(item, 'box open-part path-box', text, open);
    else if (!last) attributes = { ...attributes, class: 'path-box crumb', 'aria-hidden': 'true' };
    const group = svgElement('g', attributes, [
      svgElement('rect', { class: 'shape', width: item.width, height: PATH_HEIGHT, rx: 2.5 }),
      placedText({ ...item, height: PATH_HEIGHT }, '', [element('div', 'l1', [markWord('mark-word'), element('span', 'label', text)]), markWord('stale-word')]),
      svgElement('title', {}, text),
    ]);
    if (!last) group.addEventListener('click', () => go(item.name));
    nodes.push(group);
  });
  return svgElement('g', { class: 'path-row' }, nodes);
}

// Only the change view shows a box with `changeOnly` and a line with
// `removed` (12b).
function drawLevel(svg, view, entering) {
  const { level, parts, levels, relations } = view;
  const { data } = level;
  const all = view.view === 'change';
  const places = placesOf(level, all);
  // The lines of the data and of the places have the same order (14a).
  const lines = svgElement('g', { class: 'lines' });
  places.lines.forEach((place, at) => {
    if (place.removed && !all) return;
    lines.appendChild(lineGroup(place, data.lines[at], parts, relations));
  });
  const shown = places.boxes.filter((place) => all || !place.changeOnly);
  shown.sort((a, b) => a.y - b.y || a.x - b.x);
  const boxes = svgElement('g', { class: 'boxes' });
  const frames = svgElement('g', { class: 'frames' });
  const readers = userReaders(parts, relations);
  for (const place of shown) {
    const part = parts.get(place.part);
    if (!part) continue;
    const look = {
      outside: place.band.endsWith('level'),
      insideCount: insideOf(levels.get(place.part), all),
      open: () => view.open(place.part),
      readers: readers.get(place.part),
    };
    if (place.look && place.look !== 'large') {
      (place.look === 'frame' ? frames : boxes).appendChild(itemGroup(place, part, look));
      continue;
    }
    const group = part.folder ? folderGroup(place, part, {
      ...look,
      items: part.folder.items.map((name) => parts.get(name).label).join(', '),
      counts: all && view.counts.get(part.name),
    }) : boxGroup(place, place.look ? { ...part, label: place.name, line: place.text } : { ...part, label: place.name || part.label, chosen: places.request }, look);
    boxes.appendChild(group);
  }
  for (const place of quietPlaces(places, view.model)) boxes.appendChild(quietGroup(place, parts.get(place.part), view.model.nodes.get(place.part)));
  const words = svgElement('g', { class: 'words' }, [
    places.request && requestNode(places.request),
    places.lines.filter((line) => line.word && !line.quiet && (all || !line.removed)).map((line) => wordNode(line.word)),
    (places.rows || []).map((row) => rowNode(row, view.open)),
  ]);
  const path = pathGroup(places, all, data.open, view.go, view.texts);
  if (entering) {
    lines.classList.add('entering');
    boxes.classList.add('entering');
  }
  svg.setAttribute('class', `map view-${view.view}${places.request ? ' has-request' : ''}`);
  svg.replaceChildren(path, frames, lines, words, boxes);
}

function boxesOf(svg, name) {
  return [...svg.querySelectorAll('.box')].filter((box) => box.dataset.part === name);
}

function linesOf(svg, name) {
  return [...svg.querySelectorAll('.line')]
    .filter((line) => line.dataset.from === name || line.dataset.to === name);
}

// Last in their group, the lines are above the other lines and under the
// boxes.
function raiseLines(lines) {
  for (const line of lines) line.parentNode.appendChild(line);
}

// The look "under the pointer" of a part and of its lines (12b, D94).
function lightPart(svg, name, on) {
  for (const box of boxesOf(svg, name)) box.classList.toggle('lit', on);
  const lines = linesOf(svg, name);
  for (const line of lines) line.classList.toggle('lit', on);
  if (on) raiseLines(lines);
}

// The selected part and its lines (12b). In the impact view its lines keep
// the look of their mark.
function showSelection(svg, name, lines) {
  for (const box of svg.querySelectorAll('.box')) {
    const chosen = box.dataset.part === name;
    box.classList.toggle('selected', chosen);
    box.setAttribute('aria-pressed', chosen ? 'true' : 'false');
  }
  const chosen = name === null || !lines ? [] : linesOf(svg, name);
  for (const line of svg.querySelectorAll('.line')) line.classList.toggle('chosen', chosen.includes(line));
  raiseLines(chosen);
}
// The marks on the drawing (12c): classes on a box or a line, the word
// of a box, the sign of a new or removed line. The style has the colours.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'seed', 'stale'];

function clearMarks(svg) {
  svg.classList.remove('has-focus');
  for (const node of svg.querySelectorAll('.box, .line, .frame')) node.classList.remove(...MARK_CLASSES);
  for (const word of svg.querySelectorAll('.mark-word, .stale-word')) {
    word.hidden = true;
    word.textContent = '';
  }
  // Only the signs of the lines: the button `<n> inside ›` has a sign too.
  for (const sign of svg.querySelectorAll('.line > .sign')) sign.remove();
  for (const box of svg.querySelectorAll('.box')) box.setAttribute('aria-label', box.dataset.label);
}

// `mark` is { classes, word, stale }.
function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  const word = box.querySelector('.mark-word');
  // The last path box shows the sign of the mark (20b); the frame takes
  // its colour and its pattern.
  const path = box.classList.contains('path-box');
  word.textContent = path ? mark.word[0] : mark.word;
  if (path) box.ownerSVGElement.querySelector('.frame').classList.add('marked', ...mark.classes);
  word.hidden = false;
  if (mark.stale) {
    box.classList.add('stale');
    const stale = box.querySelector('.stale-word');
    stale.textContent = NOT_UPDATED;
    stale.hidden = false;
  }
  box.setAttribute('aria-label', `${box.dataset.label}, ${mark.word}${mark.stale ? `, ${NOT_UPDATED}` : ''}`);
}

// The first of 0.5, 0.4, 0.6, 0.3, 0.7 of the length of the line not
// within 12 points of the frame top or bottom (12c).
function signPoint(path, frame) {
  const length = path.getTotalLength();
  const near = (point) => frame !== null
    && point.x > frame.x - 12 && point.x < frame.x + frame.width + 12
    && (Math.abs(point.y - frame.y) < 12 || Math.abs(point.y - frame.y - frame.height) < 12);
  for (const part of [0.5, 0.4, 0.6, 0.3, 0.7]) {
    const point = path.getPointAtLength(length * part);
    if (!near(point)) return point;
  }
  return path.getPointAtLength(length / 2);
}

// A square of 14 × 14 points with the sign in its middle.
function addSign(line, text, frame) {
  const point = signPoint(line.querySelector('.path'), frame);
  line.appendChild(svgElement('g', { class: 'sign', 'aria-hidden': 'true' }, [
    svgElement('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgElement('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

// `frame` is the frame that the view draws, or null.
function paintChange(svg, marks, frame) {
  clearMarks(svg);
  for (const box of svg.querySelectorAll('.box')) {
    const mark = box.classList.contains('open-part') ? marks.open : marks.boxes.get(box.dataset.part);
    if (mark) markBox(box, { classes: [mark.cls], word: mark.word, stale: mark.stale });
  }
  const marked = [];
  for (const line of svg.querySelectorAll('.line')) {
    const change = marks.lines.get(lineKey(line.dataset.from, line.dataset.to));
    if (change !== 'new' && change !== 'removed') continue;
    line.classList.add('marked', change === 'new' ? 'm-new' : 'm-removed');
    addSign(line, change === 'new' ? '+' : '−', frame);
    marked.push(line);
  }
  raiseLines(marked);
}

// `impact` is null with no selected part.
function paintImpact(svg, impact) {
  clearMarks(svg);
  if (impact === null) return;
  svg.classList.add('has-focus');
  for (const box of svg.querySelectorAll('.box')) {
    const name = box.dataset.part;
    const mark = box.classList.contains('open-part') ? null : impact.boxes.get(name);
    if (mark) {
      markBox(box, {
        classes: [mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect'],
        word: impactWord(mark),
        stale: false,
      });
    } else if (impact.seeds.has(name) || box.classList.contains('open-part')) {
      box.classList.add('seed');
    } else {
      box.classList.add('dim');
    }
  }
  const marked = [];
  for (const line of svg.querySelectorAll('.line')) {
    const mark = impact.lines.get(lineKey(line.dataset.from, line.dataset.to));
    if (!mark) continue;
    line.classList.add('marked', mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect');
    marked.push(line);
  }
  raiseLines(marked.filter((line) => line.classList.contains('indirect')));
  raiseLines(marked.filter((line) => line.classList.contains('direct')));
}
// The motion between two views (12b, "The motion"; issue #6, D292): the
// boxes, the frame, the lines and the viewBox go to the places of the new
// view in 0.2 s, ease-out; the tool calculated both (D91). A changed
// route goes through the forms between its old and new points, so a line
// never leaves its boxes. What only the new view has comes in during the
// second half. With `prefers-reduced-motion: reduce`, all jump.

const MOTION_MS = 200;
// The points of a route for the change of its form.
const SAMPLES = 40;
let motionRun = 0;

const numbersOf = (text) => (text || '').split(/[\s,()a-zA-Z]+/).filter(Boolean).map(Number);
const between = (a, b, t) => a + (b - a) * t;
const keyOf = (line) => lineKey(line.dataset.from, line.dataset.to);
// The opacity at the time p; at the end no attribute stays, as in a jump.
function fade(node, p, opacity) {
  if (p < 1) node.style.opacity = opacity;
  else node.removeAttribute('style');
}

// The points along `d`, measured on the path of the line.
function samplesOf(path, d) {
  path.setAttribute('d', d);
  const length = path.getTotalLength();
  return Array.from({ length: SAMPLES + 1 }, (_, i) => path.getPointAtLength(length * i / SAMPLES));
}

// The drawing before a new view; it also stops a motion that runs.
function motionBefore(svg) {
  motionRun += 1;
  const boxes = new Map();
  for (const box of svg.querySelectorAll('.boxes > .box')) boxes.set(box.dataset.part, box.getAttribute('transform'));
  const lines = new Map();
  for (const line of svg.querySelectorAll('.lines > .line')) {
    lines.set(keyOf(line), { d: line.querySelector('.path').getAttribute('d'), head: line.querySelector('.head').getAttribute('d') });
  }
  const frame = svg.querySelector('.frame');
  return { boxes, lines, frame: frame && frame.getAttribute('height'), view: svg.getAttribute('viewBox') };
}

// Each step sets its attributes at the time p (0 to 1) and the eased time
// e; at p = 1 each element is as the view drew it.
function motionSteps(svg, before) {
  const steps = [];
  const comeIn = (nodes) => steps.push((p) => {
    for (const node of nodes) fade(node, p, Math.max(0, 2 * p - 1));
  });
  for (const box of svg.querySelectorAll('.boxes > .box')) {
    const old = before.boxes.get(box.dataset.part);
    const now = box.getAttribute('transform');
    if (old === undefined) comeIn([box]);
    else if (old !== now) {
      const [ax, ay] = numbersOf(old);
      const [bx, by] = numbersOf(now);
      steps.push((p, e) => box.setAttribute('transform', p < 1 ? `translate(${between(ax, bx, e)} ${between(ay, by, e)})` : now));
    }
  }
  for (const line of svg.querySelectorAll('.lines > .line')) {
    const old = before.lines.get(keyOf(line));
    const path = line.querySelector('.path');
    const d = path.getAttribute('d');
    if (old === undefined) comeIn(line.querySelectorAll('.path, .head, .sign'));
    else if (old.d !== d) {
      const from = samplesOf(path, old.d);
      const points = samplesOf(path, d);
      const head = line.querySelector('.head');
      // The tip of an arrow is the first point of its path.
      const [ax, ay] = numbersOf(old.head);
      const [bx, by] = numbersOf(head.getAttribute('d'));
      const signs = line.querySelectorAll('.sign');
      steps.push((p, e) => {
        path.setAttribute('d', p < 1 ? `M${points.map((b, i) => `${between(from[i].x, b.x, e)} ${between(from[i].y, b.y, e)}`).join('L')}` : d);
        if (p < 1) head.setAttribute('transform', `translate(${(ax - bx) * (1 - e)} ${(ay - by) * (1 - e)})`);
        else head.removeAttribute('transform');
        for (const node of signs) fade(node, p, p * p);
      });
    }
  }
  const frame = svg.querySelector('.frame');
  const height = frame && frame.getAttribute('height');
  if (frame && before.frame && before.frame !== height) {
    steps.push((p, e) => frame.setAttribute('height', p < 1 ? between(+before.frame, +height, e) : height));
  }
  const view = svg.getAttribute('viewBox');
  if (before.view && before.view !== view) {
    const a = numbersOf(before.view);
    const b = numbersOf(view);
    let set = null;
    steps.push((p, e) => {
      // A move or a size of the reader during the motion wins.
      if (set !== null && svg.getAttribute('viewBox') !== set) return;
      set = p < 1 ? a.map((n, i) => between(n, b[i], e)).join(' ') : view;
      svg.setAttribute('viewBox', set);
      const [x, y, w] = numbersOf(set);
      placeDots(svg.parentNode, x, y, svg.clientWidth / w);
    });
  }
  return steps;
}

function motionAfter(svg, before) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const run = motionRun;
  const steps = motionSteps(svg, before);
  if (steps.length === 0) return;
  const start = performance.now();
  const frame = (time) => {
    if (run !== motionRun) return;
    const p = Math.min(1, Math.max(0, time - start) / MOTION_MS);
    const e = 1 - (1 - p) ** 3;
    for (const step of steps) step(p, e);
    if (p < 1) requestAnimationFrame(frame);
  };
  frame(start);
  requestAnimationFrame(frame);
}
// The fit, the size and the move of the picture (12b): only the viewBox
// changes, never a place (D96). The scale k = stage px / viewBox width.

const SMALLEST = 0.25;
const LARGEST = 3;
const LARGEST_FIT = 1.5;

// The dot grid of the stage moves with the picture: one dot each 20
// points, a step of 12 to 48 px on the screen, so that the dots never
// become a haze (D499).
function placeDots(stage, x, y, k) {
  let step = 20 * k;
  while (step < 12) step *= 2;
  while (step > 48) step /= 2;
  stage.style.setProperty('--dot-step', `${step}px`);
  stage.style.setProperty('--dot-x', `${(-x * k) % step}px`);
  stage.style.setProperty('--dot-y', `${(-y * k) % step}px`);
}

// `room()`: the room of the small card at the right of the stage, or 0.
function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0 };
  // The top of the stage at the last view, and whether a fit was ever
  // applied (the first layout).
  let top = stage.getBoundingClientRect().top;
  let fitted = false;
  // True from a fit to a move or a size of the reader (D171, D191).
  let automatic = false;
  // The room of the card at the last fit (D326).
  let fitRoom = 0;

  function size() {
    return { cw: stage.clientWidth, ch: stage.clientHeight };
  }

  function apply() {
    const { cw, ch } = size();
    if (cw === 0 || ch === 0) return;
    top = stage.getBoundingClientRect().top;
    svg.setAttribute('viewBox', `${camera.x} ${camera.y} ${cw / camera.k} ${ch / camera.k}`);
    placeDots(stage, camera.x, camera.y, camera.k);
    percent.textContent = `${Math.round(camera.k * 100)}%`;
    // The head of the frame stays at the left side of the stage (D331).
    const head = svg.querySelector('.frame-head');
    if (head) {
      const [x, y, end] = head.dataset.at.split(' ');
      head.setAttribute('transform', `translate(${Math.max(x, Math.min(camera.x + 8 / camera.k, end))} ${y})`);
    }
  }

  // k of the full width, a low level a little above the middle (12b).
  // `after` shows the selected box.
  function fit(after) {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    // The line of facts lies over the bottom of the stage.
    const facts = stage.querySelector('.facts');
    const ah = ch - (facts ? facts.offsetHeight : 0) - 8;
    // The card never changes k: a readable picture goes under the card,
    // from 8 px at the left; else it is centred left of the card (D331).
    fitRoom = room();
    const k = Math.max(Math.min((cw - 16) / W, ah / H, LARGEST_FIT), 0.01);
    camera.k = k;
    camera.x = (W - Math.max(cw - fitRoom, W * k + 16) / k) / 2;
    camera.y = -Math.max(0, ah / k - H) * 0.35;
    fitted = true;
    apply();
    if (after) after();
    automatic = true;
  }

  // A new size of the stage, not of the window (the note, 12b): the first
  // layout fits; later the scale and the place stay.
  function follow() {
    if (!fitted) {
      fit();
      return;
    }
    const now = stage.getBoundingClientRect().top;
    camera.y += (now - top) / camera.k;
    apply();
  }

  function scaleAt(factor, px, py) {
    // A fit can be under SMALLEST: then `−` keeps k.
    const k = Math.min(LARGEST, Math.max(Math.min(SMALLEST, camera.k), camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    automatic = false;
    apply();
  }

  // A move of the page itself keeps the automatic fit (12b, "Showing a
  // box"; D191).
  function shift(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  function moveBy(dx, dy) {
    automatic = false;
    shift(dx, dy);
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // In a frame the wheel first belongs to the page around it. A press in
  // the stage makes the map active; a press outside, the loss of the focus
  // or Escape ends it (D170).
  const framed = inFrame();
  let active = !framed;
  const activate = (on) => {
    if (!framed) return;
    active = on;
    stage.classList.toggle('active', on);
  };
  // A touch in the stage does not make it active: touch has no wheel.
  document.addEventListener('pointerdown', (event) => {
    const inside = stage.contains(event.target);
    if (!(inside && event.pointerType === 'touch')) activate(inside);
  }, true);
  window.addEventListener('blur', () => activate(false));

  // Ctrl or Cmd (and a pinch) sizes around the pointer; no key moves. Not
  // active, or over the card or the legend: not prevented, so the card
  // scrolls (D332).
  stage.addEventListener('wheel', (event) => {
    if (!active || event.target.closest('.card, .legend')) return;
    event.preventDefault();
    const box = stage.getBoundingClientRect();
    if (event.ctrlKey || event.metaKey) {
      scaleAt(Math.exp(-event.deltaY * 0.01), event.clientX - box.left, event.clientY - box.top);
    } else {
      moveBy(-event.deltaX, -event.deltaY);
    }
  }, { passive: false });

  return {
    fit,
    follow,
    isAutomatic: () => automatic,
    // The card changed the free width since the automatic fit (12b, D326).
    roomChanged: () => automatic && fitRoom !== room(),
    // The map in a frame takes the wheel; `release` ends it (Escape).
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAtCentre,
    moveBy,
    shift,
    setPicture(width, height) {
      camera.width = width;
      camera.height = height;
      apply();
    },
  };
}

// The smallest move that shows a box with 16 px of space in the free area:
// the stage less `room` and the line of facts (12b).
function revealBox(stage, box, camera, room) {
  const s = stage.getBoundingClientRect();
  const r = box.querySelector('.shape').getBoundingClientRect();
  const facts = stage.querySelector('.facts');
  const bottom = s.bottom - (facts ? facts.offsetHeight : 0);
  const by = (low, high, start, end) => {
    if (low >= start && high <= end) return 0;
    return low < start || high - low > end - start - 32 ? start + 16 - low : end - 16 - high;
  };
  const dx = by(r.left, r.right, s.left, s.right - room);
  const dy = by(r.top, r.bottom, s.top, bottom);
  if (dx !== 0 || dy !== 0) camera.shift(dx, dy);
}

// The move with the main button on the empty stage (12b); less than 3 px
// is a click. In a frame a touch never moves the picture (D170).
function followDrag(svg, camera, onClick) {
  const framed = inFrame();
  let press = null;
  svg.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest('.box, .crumb')) return;
    const still = framed && event.pointerType === 'touch';
    press = { x: event.clientX, y: event.clientY, lastX: event.clientX, lastY: event.clientY, moved: false, still };
    if (still) return;
    try {
      svg.setPointerCapture(event.pointerId);
    } catch (error) {
      // A pointer that is no longer active: the move works without it.
    }
  });
  svg.addEventListener('pointermove', (event) => {
    if (!press || press.still) return;
    if (!press.moved && Math.hypot(event.clientX - press.x, event.clientY - press.y) >= 3) {
      press.moved = true;
      svg.classList.add('moving');
    }
    if (press.moved) {
      camera.moveBy(event.clientX - press.lastX, event.clientY - press.lastY);
    }
    press.lastX = event.clientX;
    press.lastY = event.clientY;
  });
  const end = (event, click) => {
    if (!press) return;
    if (click && !press.moved) onClick();
    press = null;
    svg.classList.remove('moving');
    if (svg.hasPointerCapture(event.pointerId)) svg.releasePointerCapture(event.pointerId);
  };
  svg.addEventListener('pointerup', (event) => end(event, true));
  svg.addEventListener('pointercancel', (event) => end(event, false));
}
// What lies over the picture (12a): the line of facts with the button
// `Legend`.

// The line of facts: the counts of the level, and the parts with no
// description (D52).
function showFacts(node, level, buttons, notRead, parts) {
  const facts = level.data.facts;
  const items = [
    plural(facts.parts, 'part', 'parts'),
    plural(facts.relations, 'relation', 'relations'),
  ];
  if (facts.outside > 0) {
    items.push(plural(facts.outside, 'related part outside', 'related parts outside'));
  }
  // The same count as the head and as `N parts`: each box of the frame,
  // a folder and a data store too (D269), not a folder of files (D503).
  if (facts.noDescription > 0) {
    const folders = level.data.parts.filter((name) => hasFiles(parts.get(name))).length;
    items.push(`${facts.noDescription} of ${plural(facts.parts - folders, 'part', 'parts')} ${facts.noDescription === 1 ? 'has' : 'have'} no description`);
  }
  // The languages that no reader reads, on the first picture (D209).
  if (level.data.open === null && notRead.length > 0) {
    items.push(`not read: ${notRead.map((item) => `${item.language} ${plural(item.files, 'file', 'files')}`).join(', ')}`);
  }
  const text = element('span', 'facts-text', items.join(' · '), { title: items.join(' · ') });
  node.replaceChildren(text, ...buttons.filter(Boolean));
  node.hidden = false;
}
// The note under the bar (12a): the snapshot line, the summary of the
// change view, and the impact help. Hidden with no item.

function utcMinute(text) {
  return `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;
}

// In a shared page with the stop date from the service (14e, D89).
function snapshotLine(data) {
  let commit = 'no commit yet';
  if (data.commit) {
    commit = `commit ${data.commit.id.slice(0, 7)}`;
    if (data.uncommitted) commit += ', with changes that are not committed';
  }
  const shared = data.mode === 'shared';
  const stops = shared && data.stops ? ` · this link stops on ${utcMinute(data.stops)}` : '';
  return element('span', 'snapshot', [
    element('strong', null, shared ? 'Shared snapshot' : 'Snapshot'),
    ` · ${commit} · made ${utcMinute(data.made)}${stops}`,
  ]);
}

// Four counts, then the words of the compared point (12c, D99).
function changeSummary(data, levelChange) {
  const words = element('span', 'compared', comparedWords(data.compared, data.uncommitted));
  const title = comparedTitle(data.compared);
  if (title) words.title = title;
  if (!levelChange) return element('span', 'summary-line', words);
  const counts = element('span', 'tallies', SUMMARY.map((key) => countNode(levelChange.counts, key, levelChange.counts[key] ? 'tally ' : 'tally zero ')));
  counts.title = 'The parts in this picture, by mark';
  return element('span', 'summary-line', [counts, words]);
}

// The sentence of the impact view (12c, D187).
function impactLine(label, { usedBy, uses }) {
  const sign = (cls, text) => element('span', `impact-sign ${cls}`, text, { 'aria-hidden': 'true' });
  const name = element('strong', null, label);
  return element('span', 'impact-line', [
    usedBy ? [sign('i-usedby', '▲'), ' If you change ', name, `, ${plural(usedBy, 'part that uses it', 'parts that use it')} may break.`]
      : ['Nothing on the map uses ', name, '.'],
    uses ? [' ', sign('i-uses', '▼'), ` It needs ${plural(uses, 'part', 'parts')}.`] : ' It needs no other part on the map.',
  ]);
}

// With the notices of a changed position (12f).
function showNote(node, data, change, state, notices, impact, label) {
  node.replaceChildren();
  if (data.mode !== 'local') append(node, snapshotLine(data));
  if (state.view === 'change') {
    append(node, changeSummary(data, change ? change.level(state.open) : null));
  }
  if (state.view === 'impact' && state.sel === null) {
    append(node, element('span', 'help', 'Select a part to see what can break if you change it.'));
  }
  if (state.view === 'impact' && impact) append(node, impactLine(label, impact));
  for (const text of notices) append(node, element('span', 'notice', text));
  node.hidden = node.childNodes.length === 0;
}
// The legend panel (12c, "The legend panel", "The legend of each view";
// D184): only the marks and the signs of the view.

// The sample (its classes) and the words; words between backticks are in
// the code style.
const FRAME_ENTRIES = [
  ['frame', 'The frame holds the parts of this picture. The boxes above it are the path: each one contains the next.'],
  ['line contains', '`contains`'],
];
const OUTSIDE_ENTRY = ['box outside', 'A related part outside this picture.'];
const FOLDER_ENTRY = ['box folder', 'A folder of the repository. `N inside ›` opens it.'];
const VIEW_ENTRIES = {
  structure: [
    ['line', 'An exact relation: "A uses B". The arrow is at the part that is used.'],
    ['line dashed', 'An approximate relation: the map found it by a name, and it can be wrong.'],
  ],
  change: [
    ['box m-new', '+ new'],
    ['box m-changed', '~ changed, or a part inside it changed'],
    ['box m-removed', '− removed'],
    ['box m-affected', '! may be affected: it directly uses a changed part, or it is a data store that a changed part uses'],
    ['stale', 'The part changed, and its description did not.'],
    ['line m-new', 'a new relation: a "+" sign on the line'],
    ['line m-removed', 'a removed relation: a "−" sign, and the line is dashed'],
    ['line quiet', 'a relation that did not change: quieter in this view'],
  ],
  impact: [
    ['box i-usedby direct', '▲ used by, direct: it uses the selected part'],
    ['box i-usedby indirect', '▲ used by, indirect: through other parts'],
    ['box i-uses direct', '▼ uses, direct: the selected part uses it'],
    ['box i-uses indirect', '▼ uses, indirect: through other parts'],
  ],
};

// A box, a line (with its sign when it is new or removed), the frame, or
// a word on a box.
function sample(classes) {
  if (classes === 'stale') return element('span', 'sample word-sample', NOT_UPDATED);
  if (classes === 'none') return element('span', 'sample word-sample none', 'no description yet');
  if (classes.startsWith('role ')) return roleSign(classes.slice(5), null);
  const node = element('span', `sample ${classes}`);
  node.setAttribute('aria-hidden', 'true');
  if (classes === 'line m-new') append(node, element('span', 'sign-sample', '+'));
  if (classes === 'line m-removed') append(node, element('span', 'sign-sample', '−'));
  return node;
}

// The words of a part with no description, when the map has one (D184).
function noDescriptionEntry(data) {
  const code = data.now.parts.filter((part) => isCode(part) && !hasFiles(part));
  const n = code.filter((part) => !part.description).length;
  if (n === 0) return [];
  const many = code.length === 1 ? 'part' : 'parts';
  return [['none', `The part has no description. This map has ${n} of ${code.length} ${many} with no description.`]];
}

// The shapes of the roles with a sign, when the map has such a part (D216).
function roleEntries(data) {
  const entries = {
    outside: 'An outside service: a service of another owner that the code calls.',
    job: 'A job: code that runs on a time or on a message, not on a request.',
  };
  return Object.keys(ROLE_SIGNS).filter((role) => data.now.parts.some((part) => part.role === role))
    .map((role) => [`role ${role}`, entries[role]]);
}

// A shared map opens in the view of its version (D84), so the last line is
// the version of the share (D345).
const VERSION_LINE = 'Version: ikarita 0.1.0-alpha.27';

// The version of an older committed map: a `<meta>` of the pages of
// `open` only, never in a share (D497).
function olderMap() {
  const meta = document.querySelector('meta[name="ikarita-map-older"]');
  return meta && meta.content;
}

// For the view and the picture (20b).
function showLegend(node, data, view, places) {
  const has = (test) => places.boxes.some(test);
  const entries = FRAME_ENTRIES.concat(
    has((place) => place.part.startsWith('dir:')) ? [FOLDER_ENTRY] : [],
    has((place) => place.band.endsWith('level')) ? [OUTSIDE_ENTRY] : [],
    VIEW_ENTRIES[view], roleEntries(data), noDescriptionEntry(data),
  );
  node.replaceChildren(
    element('h2', 'legend-heading', 'Marks in this view'),
    element('ul', 'legend-entries', entries.map(([classes, words]) => element('li',
      classes === 'stale' || classes === 'none' ? 'word-entry' : null,
      [sample(classes), element('span', 'words', withCode(words))]))),
    element('p', 'legend-version', VERSION_LINE),
    olderMap() ? element('p', 'legend-older', withCode(`The map files in \`docs/ikarita/\` were made by ikarita ${olderMap()}. Run \`ikarita map\` or commit to update them.`)) : '',
  );
}
// The view tabs of the bar (12a, "The bar"; 12f, "Accessibility") and the
// button `Legend` of the line of facts (12a, "The line of facts").

const tabs = () => document.querySelectorAll('#views [role="tab"]');

function showTabs(view) {
  for (const tab of tabs()) tab.setAttribute('aria-selected', tab.dataset.view === view ? 'true' : 'false');
}

function startTabs(show) {
  for (const tab of tabs()) tab.addEventListener('click', () => show(tab.dataset.view));
}

// `draw` draws the panel when it shows.
function makeLegendButton(panel, draw) {
  const button = actionButton('tool legend-button', 'Legend', () => {
    panel.hidden = !panel.hidden;
    button.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
    draw();
  }, { 'aria-controls': panel.id, 'aria-expanded': 'false' });
  // A small mark when the committed map is older (D497).
  if (olderMap()) {
    button.classList.add('older');
    button.title = 'The map files in docs/ikarita/ are older than ikarita 0.1.0-alpha.27';
  }
  return button;
}
// The path in the bar and the button `Parts` (12d), and the words of the
// live region after a new level (12f, "Accessibility").

const TREE_KEY = 'ikarita.tree';

// `go(name)` opens a level (null: level 1), `keep()` removes the
// selection; `flash` when a new level came in.
function showPath(node, data, parts, open, actions, flash) {
  if (open === null) {
    node.replaceChildren(element('span', 'path-root', data.repository, { title: 'The top of the repository' }));
    return;
  }
  // The only App of the root folder with the name of the repository is one
  // step with the repository (D429, D436).
  const roots = [...parts.values()].filter((part) => part.parent === null && part.name.endsWith(':.')).length;
  const merged = (part) => roots === 1 && part.parent === null && part.name.endsWith(':.') && part.label === data.repository;
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) if (!merged(part)) chain.unshift(part);
  const item = (content, title, action) => actionButton('crumb', content, (event) => action(event.detail === 0), title && { title });
  const current = (button) => { button.className = flash ? 'crumb current flash' : 'crumb current'; };
  const top = item(data.repository, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard));
  if (chain.length === 0) current(top);
  node.replaceChildren(top);
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      current(button);
      button.setAttribute('aria-current', 'location');
    }
    append(node, [element('span', 'crumb-sign', '›', { 'aria-hidden': 'true' }), button]);
  }
}

// The button `Parts` hides or shows the aside (D81).
function startPartsButton(button, main, aside, changed) {
  let shown = kept(TREE_KEY) !== 'hidden';
  const apply = () => {
    aside.hidden = !shown;
    main.classList.toggle('no-aside', !shown);
    button.setAttribute('aria-pressed', String(shown));
  };
  button.addEventListener('click', () => {
    shown = !shown;
    keep(TREE_KEY, shown ? 'shown' : 'hidden');
    apply();
    changed();
  });
  apply();
}

function levelWords(data, parts, level, open) {
  const count = plural(level.data.facts.parts, 'part', 'parts');
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}
// The rows of the list "Parts" (12d, D750): the tree of the repository in
// the snapshot (14a, "The list Parts"), which has the order of the file
// list of GitHub. No DOM code.

// The text of a row: `<reason><sign>/<name>`, a folder with a final `/`.
const ROW_TEXT = /^(?:(\d*)([-+~?]?)\/)?(.+?)(\/?)$/s;

// The key of the row above the parts that are no folder and no file. The
// key of a folder is `dir:<path>`, of a file `/<path>`, of a row with a
// part the name of the part.
const OUTSIDE = '//';

// The rows of now, or with `changed` also those of the compared point.
// Gives a part the path of its code, which only its row has.
function treeModel(data, changed) {
  const { words, rows } = data.tree;
  const parts = [...data.now.parts, ...(data.change ? data.change.removedParts : [])];
  const left = new Set(changed ? parts : data.now.parts);
  const nodes = new Map();
  // The rows by their path (D759).
  const paths = new Map();
  const add = (parent, key, label, fields) => {
    const node = { key, parent, keys: [key], label, why: '', title: '', part: null, folder: false, sign: '', children: [], ...fields };
    node.steps = [{ name: label, part: node.part, title: node.title }];
    nodes.set(key, node);
    if (parent !== null) nodes.get(parent).children.push(key);
    return node;
  };
  const addPart = (parent, part) => add(parent, part.name, part.label, { part, alone: true, title: partName(part) });
  // The parts of one row: the first is the row, each other one is under it.
  const own = (list) => list.map((at) => (left.delete(parts[at]) ? parts[at] : null));
  const under = (key, list) => list.forEach((part) => { if (part) addPart(key, part).why = part.word; });
  const numbers = (list, at) => {
    let end = at;
    while (typeof list[end] === 'number') end += 1;
    return list.slice(at, end);
  };
  const read = (parent, items, above, owner) => {
    for (let i = 0; i < items.length; i += 1) {
      const folder = Array.isArray(items[i]);
      const list = folder ? items[i] : items;
      const start = folder ? 1 : i + 1;
      const [, word, sign, name, slash] = ROW_TEXT.exec(list[start - 1]);
      const found = numbers(list, start);
      if (!folder) i += found.length;
      if (sign === '-' && !changed) continue;
      const path = above + name;
      const [part = null, ...more] = own(found);
      if (!folder) for (const item of [part, ...more]) if (item && !item.code.path) item.code.path = path;
      // A part whose name is not the name of its row says it.
      const same = part && [path, path.replace(/\.\w+$/, '')].some((text) => `/${text}`.endsWith(`/${part.label}`));
      const why = part ? [!same && part.label, words[word]].filter(Boolean).join(', ')
        : (words[word] ?? (folder || !owner ? '' : `part of ${partName(owner)}`));
      const node = add(parent, part ? part.name : `${folder ? 'dir:' : '/'}${path}`, name + slash,
        { part, folder, sign, why, title: [path + slash, part ? partName(part) : why].filter(Boolean).join(' · ') });
      paths.set(path, node.key);
      under(node.key, more);
      if (folder) read(node.key, list.slice(start + found.length), `${path}/`, part || owner);
    }
  };
  const first = numbers(rows, 0);
  const [root = null, ...more] = own(first);
  const top = add(null, '', data.repository, { carries: root && root.name });
  under('', more);
  read('', rows.slice(first.length), '', root);
  if (left.size > 0) {
    add(null, OUTSIDE, 'Outside the folder');
    [...left].sort((a, b) => codeOrder(a.label, b.label) || codeOrder(a.name, b.name)).forEach((part) => addPart(OUTSIDE, part));
  }

  // A folder whose only row is a folder is one row with it, as on GitHub;
  // each part of the row is on its name in `steps`. A folder with files
  // that are not listed is its own row.
  const chain = (parent) => {
    parent.children = parent.children.map((key) => {
      let node = nodes.get(key);
      while (node.folder && node.children.length === 1) {
        const inner = nodes.get(node.children[0]);
        if (!inner.folder || / not listed$/.test(node.why)) break;
        inner.label = node.label + inner.label;
        inner.steps.unshift(...node.steps);
        inner.keys.unshift(...node.keys);
        inner.parent = parent.key;
        if (node.part && !inner.part) ({ key: inner.key, part: inner.part, why: inner.why, title: inner.title } = node);
        for (const one of inner.keys) nodes.set(one, inner);
        node = inner;
      }
      chain(node);
      return node.key;
    });
    parent.bare = !parent.part && parent.children.every((key) => nodes.get(key).bare);
  };
  chain(top);
  if (nodes.has(OUTSIDE)) chain(nodes.get(OUTSIDE));

  // Open at the start: each folder with no part above an App (12d).
  const opened = ['', OUTSIDE];
  const leads = (key) => {
    const node = nodes.get(key);
    if (node.part) return node.part.role === 'app';
    const found = node.children.map(leads).includes(true);
    if (found && key !== '') opened.push(key);
    return found;
  };
  leads('');
  return { nodes, paths, opened };
}
// The list "Parts" in the aside (12d): its rows, clicks and keys.

// The marks of a file and a folder with no box in the change view.
const SIGN_MARKS = { '+': 'new', '?': 'new', '~': 'changed', '-': 'removed' };

// The quiet mark of a closed folder row with a marked part inside (12c).
function folderMark(view, marks) {
  if (marks.length === 0) return null;
  if (view === 'change') return { cls: 'm-changed', word: `${CHANGED_INSIDE} this folder`, sign: '~', light: true };
  const usedBy = marks.some((mark) => mark.cls === 'i-usedby');
  const uses = marks.some((mark) => mark.cls === 'i-uses');
  return {
    cls: usedBy ? 'i-usedby' : 'i-uses',
    word: `${[usedBy && USED_BY, uses && USES].filter(Boolean).join(', ')} · inside this folder`,
    sign: `${usedBy ? '▲' : ''}${uses ? '▼' : ''}`,
    light: true,
  };
}

// `world` gives the parts and the actions (isBox: a folder box, 20b).
function makeTree(aside, world) {
  const tree = element('div', 'tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  aside.replaceChildren(element('div', 'aside-label', 'Parts'), tree);
  // Only the change view has removed rows (12d).
  const { models } = world;
  const expanded = new Set([...models.plain.opened, ...models.change.opened]);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const model = () => (state.view === 'change' ? models.change : models.plain);
  const nodeOf = (key) => model().nodes.get(key);
  // The row of the repository holds the part of the root folder that has
  // no row; one row can have more than one key.
  const keyOf = (name) => (nodeOf(name) || (nodeOf('').carries === name ? nodeOf('') : { key: null })).key;
  const rowOf = (key) => (key === null ? null : tree.querySelector(`[data-key="${CSS.escape(key)}"]`));
  const rows = () => [...tree.querySelectorAll('.row')];
  // From the repository down.
  const above = (name) => {
    const keys = [];
    const start = nodeOf(keyOf(name));
    for (let node = start && start.parent !== null ? nodeOf(start.parent) : null; node; node = node.parent === null ? null : nodeOf(node.parent)) {
      keys.unshift(node.key);
    }
    return keys;
  };
  // The part or the folder box of a row, or null (20b): of the name under
  // the pointer in a row with more than one part (D753).
  const target = (node, event) => {
    const name = event && event.target.closest('[data-step]');
    if (name) return name.dataset.step;
    return node.part ? node.part.name : node.keys.findLast(world.isBox) || null;
  };
  const ownMark = (node) => {
    if (node.part || node.carries) return node.keys.map((key) => world.markOf(key || node.carries)).findLast(Boolean);
    const mark = state.view === 'change' && CHANGE_MARKS[SIGN_MARKS[node.sign]];
    return mark ? { ...mark, sign: mark.word[0] } : null;
  };
  const marksBelow = (node) => node.children.map(nodeOf).flatMap((child) => [ownMark(child) || [], marksBelow(child)].flat());
  const isOpen = (node) => node.keys.includes(state.open) || (node.key === '' && (state.open === null || state.open === node.carries));

  const markNode = (mark) => mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word });

  function row(node, depth) {
    const { key } = node;
    const has = node.children.length > 0;
    const open = expanded.has(key);
    const selected = state.sel !== null && node.keys.includes(state.sel);
    const top = key === '' || key === OUTSIDE;
    const item = element('div', 'row', null, {
      'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1, 'aria-selected': selected, ...(has && { 'aria-expanded': open }),
    });
    item.style.paddingLeft = `${8 + 13 * depth}px`;
    for (const [name, on] of Object.entries({
      open: isOpen(node), selected, repository: key === '', outside: key === OUTSIDE, bare: node.bare && !top,
      file: !node.folder && !node.part, removed: node.sign === '-' || (node.part && world.removed.has(node.part.name)),
    })) item.classList.toggle(name, Boolean(on));
    if (node.keys.includes(state.open)) item.setAttribute('aria-current', 'location');
    const names = node.steps.map((step) => {
      const [, name, slash] = /^(.*?)(\/?)$/s.exec(step.name);
      const part = node.steps.length > 1 && step.part;
      return element('span', null, [name, slash && element('span', 'slash', slash)], part && { 'data-step': part.name, title: step.title });
    });
    append(item, [
      key === '' ? element('span', 'repo-icon', null, { 'aria-hidden': 'true' })
        : element('span', `chev${has ? '' : ' none'}${open ? ' turned' : ''}`, has ? '›' : null, { 'aria-hidden': 'true' }),
      // A part that is no folder and no file has the shape of its box.
      !top && (node.alone ? partIcon(node.part) : pathIcon(node.folder)),
      element('span', 'name', names, { title: node.title }),
      node.why && element('span', 'why', node.why),
      markNode(ownMark(node) || (has && !open && state.view !== 'structure' && folderMark(state.view, marksBelow(node)))),
    ]);
    return item;
  }

  function render() {
    const focused = tree.contains(document.activeElement);
    const items = [];
    const walk = (node, depth) => {
      items.push(row(node, depth));
      if (expanded.has(node.key)) for (const child of node.children) walk(nodeOf(child), depth + 1);
    };
    walk(nodeOf(''), 0);
    if (nodeOf(OUTSIDE)) walk(nodeOf(OUTSIDE), 0);
    tree.replaceChildren(...items);
    focusKey = [focusKey, keyOf(state.sel), keyOf(state.open), ''].find((key) => key !== null && rowOf(key));
    rowOf(focusKey).tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  // A box under the pointer marks its row, or with a dashed line its
  // nearest row that shows (D94).
  function markFromMap(part, on) {
    for (const item of tree.querySelectorAll('.lit, .hint')) item.classList.remove('lit', 'hint');
    lit = on ? part : null;
    if (!on) return;
    if (rowOf(keyOf(part))) rowOf(keyOf(part)).classList.add('lit');
    else {
      const key = above(part).reverse().find((item) => rowOf(item));
      if (key !== undefined) rowOf(key).classList.add('hint');
    }
  }

  // Only the aside scrolls, never the page or a page around a frame, as
  // `scrollIntoView` would (D169).
  function reveal(item) {
    const area = aside.getBoundingClientRect();
    const box = item.getBoundingClientRect();
    if (box.top < area.top) aside.scrollTop -= Math.ceil(area.top - box.top);
    else if (box.bottom > area.bottom) aside.scrollTop += Math.ceil(box.bottom - area.bottom);
  }

  // The rows above the open and the selected part expand; the selected
  // row scrolls into the aside.
  function show(next) {
    const moved = next.open !== state.open || next.sel !== state.sel;
    state = next;
    if (moved) {
      for (const part of [state.open, state.sel]) if (part !== null) above(part).forEach((key) => expanded.add(key));
      if (!tree.contains(document.activeElement)) focusKey = null;
    }
    render();
    if (moved) reveal(rowOf([keyOf(state.sel), keyOf(state.open), ''].find((key) => key !== null && rowOf(key))));
  }

  function toggle(key) {
    if (!expanded.delete(key)) expanded.add(key);
    focusKey = key;
    render();
  }
  // A click on a row (12d): its part, else its rows; a file with no part
  // only gets the focus, which shows its reason (D755).
  const act = (key, event) => {
    const node = nodeOf(key);
    const name = target(node, event);
    focusKey = key;
    if (key === '') world.show(null);
    else if (name !== null) {
      // The row of a quiet box opens too (D759).
      if (!node.part && node.children.length > 0 && (canOpen(key) || state.sel !== name || !expanded.delete(key))) expanded.add(key);
      world.show(name);
    }
    else if (node.children.length > 0) toggle(key);
    else focusRow(rowOf(key));
  };
  const canOpen = (key) => target(nodeOf(key)) !== null && world.canOpen(target(nodeOf(key)));
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  // No `dblclick`: the first click drew the rows again. A double click
  // opens a part with parts inside.
  tree.addEventListener('click', (event) => {
    const item = event.target.closest('.row');
    if (!item) return;
    const key = item.dataset.key;
    const chevron = event.target.closest('.chev:not(.none)');
    if (event.detail === 2 && !chevron && canOpen(key)) world.open(target(nodeOf(key), event), false);
    if (event.detail > 1 && !chevron && (canOpen(key) || !nodeOf(key).part)) return;
    if (chevron) toggle(key);
    else act(key, event);
  });
  tree.addEventListener('keydown', (event) => {
    const item = event.target.closest('.row');
    if (!item || event.ctrlKey || event.metaKey || event.altKey) return;
    const all = rows();
    const at = all.indexOf(item);
    const key = item.dataset.key;
    const has = item.hasAttribute('aria-expanded');
    const open = expanded.has(key) && has;
    const parent = nodeOf(key).parent;
    const action = {
      ArrowDown: () => focusRow(all[at + 1]),
      ArrowUp: () => focusRow(all[at - 1]),
      Home: () => focusRow(all[0]),
      End: () => focusRow(all[all.length - 1]),
      ArrowRight: () => (open ? focusRow(all[at + 1]) : has && toggle(key)),
      ArrowLeft: () => (open && key !== '' ? toggle(key) : parent !== null && focusRow(rowOf(parent))),
      Enter: () => (canOpen(key) ? world.open(target(nodeOf(key)), true) : act(key)),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
  });
  const pointer = (on) => (event) => {
    const item = event.target.closest('.row');
    const name = item && !item.contains(event.relatedTarget) ? target(nodeOf(item.dataset.key)) : null;
    if (name !== null) world.light(name, on);
  };
  onHover(tree, pointer);
  return { show, markFromMap };
}
// The lists of the card (12e): the neighbours (14a), "Uses", "Used by",
// and "Entry points and pages".

function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : element('span', 'count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The first 30 rows, then the rest behind `and N more` (D314).
function longList(cls, rows) {
  return [element('ul', cls, rows.slice(0, 30)),
    rows.length > 30 && element('details', 'more-items', [element('summary', null, `and ${rows.length - 30} more`), element('ul', cls, rows.slice(30))])];
}

// The lines of now of the level of the parent, and the parts at depth 2
// or more of the impact walk (07b).
function neighboursOf(part, { levels, relations, parts }) {
  const level = levels.get(part.parent ?? '');
  const lines = [];
  (level ? level.places.lines : []).forEach((place, at) => {
    if (!place.removed) lines.push({ from: place.from, to: place.to, line: level.data.lines[at] });
  });
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name)
    .map((item) => ({ part: item[other], line: item.line, direct: directOf(item.line, relations), reads: folderReads(item.from, item.to, parts, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const indirect = (forward) => [...walkFrom([part.name], lines, forward).values()].filter((depth) => depth > 1).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

function partLink(part, cls, go) {
  return actionButton(`part-link ${cls}`, [element('span', 'link-kind', part.word), ' ', part.label], () => go(part.name));
}

// A sample of the line, the other part, how the relation was found (D48),
// and its places (D28).
function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct, reads }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return element('li', 'neighbour', [
      element('div', 'neighbour-head', [
        element('span', `line-sample ${how}`, null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      element('div', 'how', withCode(`${how}: ${foundWords(line, direct, reads)}`)),
      element('div', 'places', (direct ? direct.found : []).map((found) => placeNode(world.links, found.place, false))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? element('ul', 'neighbours', rows) : element('p', 'none-here', 'None in this picture.'),
    indirect > 0 && element('p', 'indirect-count', `Indirect: ${plural(indirect, 'more part', 'more parts')}, through the parts above.`),
  ]);
}

function insideParts(name, all) {
  return [...all.values()].filter((part) => {
    for (let up = part.parent; up !== null; up = all.has(up) ? all.get(up).parent : null) if (up === name) return true;
    return false;
  });
}

// The entry points by interface type, label and place, then the pages by
// label and place (02b).
function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : INTERFACE_BADGES.findIndex(([value]) => value === item.item.interface));
  const [p, q] = [a.item.place, b.item.place];
  return rank(a) - rank(b) || codeOrder(a.item.label, b.item.label) || codeOrder(p.path, q.path)
    || (p.line ?? -1) - (q.line ?? -1);
}

// "Entry points and pages" of the part and its parts inside (D33, D111).
function entrySection(part, world) {
  const items = [];
  const owners = [part, ...insideParts(part.name, world.parts)];
  for (const owner of owners) {
    // The card of the way in has the routes in their own list (33a).
    for (const item of owner.entryPoints) if (item.interface !== 'rest' || !hasFacts(part) || hasFiles(part)) items.push({ item, owner, page: false, change: null });
    for (const item of owner.pages) items.push({ item, owner, page: true, change: null });
  }
  const changes = world.view === 'change' && world.change
    ? [...owners, ...insideParts(part.name, new Map([...world.parts, ...world.removed])).filter((p) => world.removed.has(p.name))] : [];
  for (const owner of changes) {
    const changed = world.change.part(owner.name);
    for (const [marks, page] of changed ? [[changed.entryPoints, false], [changed.pages, true]] : []) {
      for (const mark of marks) {
        const same = JSON.stringify(mark.item);
        const found = items.find((item) => item.owner === owner && item.page === page && JSON.stringify(item.item) === same);
        if (mark.change === 'removed') items.push({ item: mark.item, owner, page, change: 'removed' });
        else if (found) found.change = mark.change;
      }
    }
  }
  if (items.length === 0) return null;
  const badges = new Map(INTERFACE_BADGES);
  const rows = items.sort(itemOrder).map(({ item, owner, page, change }) => element('li', 'entry', [
    element('div', 'entry-head', [
      element('span', 'badge entry-badge', page ? 'Page' : badges.get(item.interface) || item.interface),
      element('span', 'entry-label', breakable(item.label)),
      owner !== part && [' · ', partLink(owner, 'owner', world.go)],
      change && element('span', `item-chip m-${change}`, change),
    ]),
    element('div', 'entry-place', placeNode(world.links, item.place, change === 'removed')),
  ]));
  return section('entries', 'Entry points and pages', items.length, longList('entry-list', rows));
}
// The cards of a request (33a): the routes, the files of a folder, and a
// quiet box.

// The rows of a folder in the list; `note` gives the words of a row.
function folderRows(node, world, note) {
  const rows = node.children.map((key) => {
    const child = world.nodes.get(key);
    const words = note(child);
    return element('li', null, [child.part ? partLink(child.part, 'inside-part', world.show) : pathName(child.label, 'row-name'),
      words && element('span', 'item-text', words)]);
  });
  return rows.length > 0 && section('inside-items', 'Inside', rows.length, longList('inside-list rows', rows));
}

// The card of a top folder with no part: its reason and its rows (D759).
function quietSections(part, world) {
  const { why } = part.quiet;
  return [
    why && section('about', 'Why it has no part on the map', null, element('p', null, `${why[0].toUpperCase()}${why.slice(1)}.`)),
    folderRows(part.quiet, world, (node) => node.why),
  ];
}

// The files of the settings and of the templates (33a): never a value.
function filesSection(part, world) {
  const node = /^(config|template)-folder:/.test(part.name) && world.nodes.get(part.name);
  if (!node) return null;
  const users = new Map();
  for (const { from, to, found } of world.relations) {
    if (to !== part.name) continue;
    for (const { fact, name } of found) if (fact === 'uses-setting') users.set(name, (users.get(name) || new Set()).add(from));
  }
  return folderRows(node, world, (child) => {
    if (child.folder) return child.part ? '' : child.why;
    const path = `${pathOf(part)}/${child.label}`;
    const chosen = [...world.parts.values()].filter((item) => item.role === 'data' && chooser(item) === path).map((item) => item.label);
    const count = (users.get(path) || []).size;
    return [chosen.length > 0 && `chooses ${chosen.join(', ')}`, count && plural(count, 'part uses it', 'parts use it')].filter(Boolean).join(' · ');
  });
}

// The file that sets the engine of a data store, or undefined.
function chooser(part) {
  return (part.facts.find((fact) => fact.name === 'schema' || fact.name === 'default-of') || {}).value;
}

const nearestApp = (part, parts) => [part, ...partsAbove(part, parts)].find((up) => up.role === 'app');

// The route with the path of an address, where `{x}` and `*` stand for any
// text, or a path with this text.
function routeFinder(text) {
  const asked = text.trim().replace(/^[a-z]+:\/\/[^/]*/i, '').replace(/[?#].*$/, '').replace(/(.)\/$/, '$1').toLowerCase();
  return (path) => {
    // Each second piece stands for any text.
    const pattern = path.toLowerCase().split(/(\/?\{[^}]*\}|\*+)/).map((piece, at) => (at % 2 === 0 ? piece.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
      : piece[0] === '*' ? '.*' : piece.endsWith('?}') ? '(/?[^/]+)?' : `${piece[0] === '/' ? '/' : ''}[^/]+`)).join('');
    return path.toLowerCase().includes(asked) || new RegExp(`^${pattern}/?$`).test(asked);
  };
}

// All routes of the App, by the code that answers them, each with the page
// that it shows (33a, "The routes").
function routesSection(part, world) {
  if (!part.facts.some((fact) => fact.name === 'urls')) return null;
  const app = nearestApp(part, world.parts);
  const groups = [...world.parts.values()].filter((owner) => nearestApp(owner, world.parts) === app).map((owner) => {
    const routes = new Map();
    for (const { interface: type, label, page = '—' } of owner.entryPoints) {
      const [method, path] = label.split(/ (.*)/s);
      if (type !== 'rest') continue;
      const key = `${path}\n${page}`;
      const route = routes.get(key) || { path, page, methods: '' };
      if (method !== 'ANY') route.methods += ` ${method}`;
      routes.set(key, route);
    }
    return { owner, routes: [...routes.values()].sort((a, b) => codeOrder(a.path, b.path)) };
  }).sort((a, b) => codeOrder(a.owner.code.path || '', b.owner.code.path || ''));
  const list = element('div');
  const field = element('input', 'route-field', null, { placeholder: 'Paste or type a URL', 'aria-label': 'Paste or type a URL', spellcheck: 'false' });
  const card = section('routes', 'All routes', '', [field, element('p', 'route-hint', 'At the left the URL, at the right the page that it shows (— is no page).'), list]);
  const words = (cls, text) => element('span', cls, text && breakable(text, /(?<=[/_])/));
  const draw = () => {
    const finds = routeFinder(field.value);
    const paths = new Set();
    list.replaceChildren(...groups.flatMap(({ owner, routes }) => {
      const found = routes.filter((route) => finds(route.path));
      found.forEach((route) => paths.add(route.path));
      return found.length > 0 ? element('div', 'route-group', [
        element('div', null, partLink(owner, 'owner', world.go)),
        found.map((route) => actionButton('route', [
          append(words('', route.path), element('span', 'route-method', route.methods)),
          words('route-page', route.page),
        ], () => world.go(owner.name), { title: `Select ${owner.label}` })),
      ]) : [];
    }));
    card.querySelector('.count-chip').textContent = paths.size;
    if (paths.size === 0) list.append(element('p', 'none-here', 'No route of this app has this URL.'));
  };
  field.addEventListener('input', draw);
  draw();
  return card;
}
// "Used for" of an outside service, a web address and a database (22d,
// D322, D325): each part that uses it, by the path of its parent, with
// its description and how the code reaches it.

// The parts above a part, the top first.
function partsAbove(part, all) {
  const above = [];
  for (let up = part.parent; up !== null && all.has(up); up = all.get(up).parent) above.unshift(all.get(up));
  return above;
}

// The word of the folded rows of a group (D325).
function foldWord(rows) {
  const all = (end) => rows.every((row) => end.test(row.word));
  return all(/ file$/) ? 'files' : all(/module$/) ? 'modules' : 'parts';
}

function usedForSection(part, world) {
  const found = new Map(world.relations.filter((r) => r.to === part.name && world.parts.has(r.from)).map((r) => [r.from, r]));
  const users = [...found.keys()].map((name) => world.parts.get(name));
  // A part that holds another user is no row: the part inside says more.
  const holders = new Set(users.flatMap((user) => partsAbove(user, world.parts).map((up) => up.name)));
  const rows = users.filter((user) => !holders.has(user.name));
  const groups = new Map();
  for (const user of rows) {
    // A folder of the picture only groups boxes: it is not in the path.
    const path = partsAbove(user, world.parts).filter((up) => !up.folder).map((up) => up.label).join(' › ');
    groups.set(path, [...(groups.get(path) || []), user]);
  }
  const row = (user) => element('li', 'used-row', [
    partLink(user, 'used-part', world.go),
    user.description ? element('p', 'doc', withCode(user.description.summary)) : element('p', 'no-description', 'no description yet'),
    element('div', 'how', withCode(foundWords({ insideCount: 0 }, found.get(user.name)))),
  ]);
  const list = [...groups].sort(([a], [b]) => codeOrder(a, b)).map(([path, group]) => {
    // Two or more rows with no description are one line.
    const bare = group.filter((user) => !user.description);
    const fold = bare.length > 1;
    const shown = fold ? group.filter((user) => user.description) : group;
    const more = fold && `${bare.length}${shown.length > 0 ? ' more' : ''} ${foldWord(bare)}${path && ` in \`${path}\``} with no description yet`;
    return element('li', 'used-group', [
      path && element('div', 'used-path', `${path} ›`),
      element('ul', 'used-rows', [
        ...shown.sort((a, b) => codeOrder(a.label, b.label)).map(row),
        more && element('li', 'used-row used-more', withCode(more)),
      ]),
    ]);
  });
  return section('used-for', 'Used for', rows.length,
    list.length > 0 ? element('ul', 'used-list', list) : element('p', 'none-here', 'No part of the code uses it in this map.'));
}
// The limits of the map on the card (12e, "Not looked for here"; D186).

// The part of a file (12d), else the code part of its row, else of the nearest
// folder above it (12d); or null.
function ownerOf(path, { nodes, paths }, parts) {
  for (const { name, role, code } of parts.values()) if (role !== 'data' && code.path === path && code.line === null) return name;
  for (let up = path; ; up = up.replace(/\/?[^/]*$/, '')) {
    const node = nodes.get(up && paths.get(up));
    const part = node && (node.part || parts.get(node.carries));
    if (part && isCode(part)) return part.name;
    if (up === '') return null;
  }
}

// Part name → [{ text, places }] for each entry of `notLookedFor` with a
// place; `notLookedFor` is sorted by text.
function limitsOf(notLookedFor, model, parts) {
  const all = new Map();
  for (const item of notLookedFor) {
    const owner = item.place && ownerOf(item.place.path, model, parts);
    if (!owner) continue;
    const list = all.get(owner) || all.set(owner, []).get(owner);
    if (!list.length || list.at(-1).text !== item.text) list.push({ text: item.text, places: [] });
    list.at(-1).places.push(item.place);
  }
  return all;
}

function limitSection(limits, links) {
  return limits && section('limits', 'Not looked for here', null, element('ul', 'limit-list', limits.map(({ text, places }) => element('li', 'limit', [
    element('span', null, withCode(text)),
    element('div', 'places', places.map((place) => placeNode(links, place, false))),
  ]))));
}
// The card of the selected part (12e): its head, its sections in order,
// the card of a removed part, and the large card (D43, D96, D102).

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';

function cardButton(text, primary, action) {
  return actionButton(primary ? 'card-button primary' : 'card-button', text, (event) => action(event.detail === 0));
}

// `box` on the drawing has the words of the mark and says if the part is
// outside or open.
function cardHead(part, removed, box, world) {
  // The name, then the kind line (D270); the box has the kind word first.
  const head = element('div', 'card-head', [
    element('h2', removed ? 'card-label removed' : 'card-label', part.label),
    element('div', 'card-kind', [kindNodes(part), outputWords(part).map((word) => element('span', 'chip', word))]),
  ]);
  const words = box && world.view !== 'structure'
    ? [...box.querySelectorAll('.mark-word, .stale-word')].filter((word) => !word.hidden) : [];
  if (words.length > 0) {
    const marks = [...box.classList].filter((cls) => /^(m|i)-/.test(cls)).join(' ');
    append(head, element('div', `card-marks ${marks}`, words.map((word) => element('span', word.className, word.textContent))));
  }
  const buttons = [];
  const outside = box && box.classList.contains('outside');
  const inside = box && !outside && !box.classList.contains('open-part') && !removed
    ? insideOf(world.levels.get(part.name), world.view === 'change') : 0;
  if (inside > 0) {
    buttons.push(cardButton(`Open · ${plural(inside, 'part', 'parts')} inside`, true, (keyboard) => world.open(part.name, keyboard)));
  }
  if (outside) buttons.push(cardButton('Go to this part', true, () => world.show(part.name)));
  buttons.push(cardButton('Close', false, () => world.close()));
  append(head, element('div', 'card-buttons', buttons));
  return head;
}

// Each item on its line (28a).
const itemLines = (items) => items.map((item) => element('div', null, item[0] === '+' ? item : element('code', null, item)));

// At most 5 changed files (D507).
function changedFiles(part, world) {
  const { files } = (world.view === 'change' && world.change && world.change.part(part.name)) || {};
  return files && element('li', 'fact', [`${plural(files.length, 'file', 'files')} changed:`,
    itemLines(files.length > 5 ? [...files.slice(0, 5), `+${files.length - 5} more`] : files)]);
}

// "Facts" of a part that is not code, or "What it does" with its texts and
// the age of the description (12e, D52, D117, D147, D516).
function aboutSection(part, removed, world) {
  const code = (word, value) => (word === FACT_WORDS['shown-at'] ? itemLines(value.split(', ')) : element('code', null, value));
  const facts = part.facts.length > 0 && element('ul', 'facts-list', [changedFiles(part, world), ...storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, code(word, value)]))]);
  const text = part.description;
  const bare = !isCode(part) || hasFacts(part);
  if (bare && !text) return section('about', 'Facts', null, world.edit(part, facts || element('p', 'none-here', 'None.')));
  let content = [];
  if (!text) {
    content.push(element('p', 'no-description', 'No description yet.'),
      element('p', 'agent-will', 'Your agent will describe this part the next time it changes it.'));
  } else {
    // The text of the description file, then the texts of the code. Two
    // texts, or an app with an output, name their sources (D117, D516).
    const { descriptionFile: own, manifestDescription: manifest, docComment: doc } = text;
    const texts = [[own, 'the description file'], [manifest, manifest && manifest.file], [doc, 'the doc comment']].filter(([block]) => block);
    const named = texts.length > 1 || (!own && part.outputs.length > 0);
    content = texts.map(([block, from]) => element('div', 'text-block', [
      named && element('div', 'text-from', `From ${from}`), docText(block.text), block === own && writtenLine(own, world.links)]));
  }
  const age = text && !removed ? world.ages.get(part.name) : null;
  if (ageWords(age)) {
    const changed = world.view === 'change' && world.change && world.change.part(part.name);
    content.push(element('p', changed && changed.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age),
      age.commit ? { title: age.commit } : null));
  }
  if (!removed) content = [world.edit(part, content)];
  // The base class and the module of Ruby code (D424, D426).
  if (facts) content.push(facts);
  const quiet = removed ? null : leftOutLine(world.leftOut.get(part.name) || []);
  if (quiet) content.push(element('p', 'left-out', quiet));
  if (removed) content.push(element('p', 'removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`));
  return section('about', 'What it does', null, content);
}

// In the order of the small card; the large card puts "Uses" and "Used
// by" in its second column.
function cardSections(part, removed, world) {
  if (part.quiet) return element('div', 'card-columns', element('div', 'column-a', quietSections(part, world)));
  const left = [part.folder ? insideSection(part, world) : aboutSection(part, removed, world)];
  // "Used for" comes first: what the app uses the service for (D322).
  if (!removed && (part.role === 'outside' || part.role === 'data')) left.unshift(usedForSection(part, world));
  if (!removed) left.unshift(routesSection(part, world), filesSection(part, world));
  const unknown = !hasFiles(part) && NOT_KNOWN[part.role];
  if (unknown) {
    // A host in the code does not prove a call in production (D308).
    const lines = part.facts.some((fact) => fact.name === 'host') ? [...unknown, NOT_KNOWN_HOST] : unknown;
    left.push(section('not-known', 'Not known from the code', null, element('ul', 'not-known-list', lines.map((text) => element('li', null, text)))));
  }
  if (part.tags.length > 0) {
    left.push(section('tags', 'Tags', null, element('div', 'tag-list', part.tags.map((tag) => element('span', 'tag', tag)))));
  }
  if (!removed) left.push(entrySection(part, world));
  left.push(section('code', 'Code', null, [
    element('div', null, placeNode(world.links, hasFiles(part) || (hasFacts(part) && part.code.path !== pathOf(part)) ? { path: `${pathOf(part)}/`, line: null } : part.code, removed)),
    element('p', 'stable-name', [part.folder ? 'Name: ' : 'Stable name: ', element('code', null, part.name)]),
  ]));
  if (!removed) left.push(limitSection(world.limits.get(part.name), world.links));
  // A removed part has no neighbours of now (12e).
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world);
  return element('div', 'card-columns', [element('div', 'column-a', left), element('div', 'column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

// The large card makes `covered` inert; `onSize(large)` runs after the
// button of the size.
function makeCard(stage, covered, onSize) {
  const icon = svgElement('path', {});
  const size = element('button', 'card-size', svgElement('svg', { width: 16, height: 16, 'aria-hidden': 'true' }, icon), { type: 'button' });
  const content = element('div', 'card-content');
  const body = element('div', 'card-body', content);
  const card = element('section', 'card', [size, body], { role: 'region' });
  card.hidden = true;
  stage.appendChild(card);
  let shown = null;
  const large = () => !card.hidden && card.classList.contains('large');
  function setLarge(on) {
    card.classList.toggle('large', on);
    for (const node of covered) node.inert = on;
    const words = on ? 'Make the card smaller' : 'Make the card larger';
    size.setAttribute('aria-label', words);
    size.title = words;
    icon.setAttribute('d', on ? SMALLER : LARGER);
  }
  size.addEventListener('click', () => {
    setLarge(!large());
    onSize(large());
  });
  setLarge(false);
  return {
    // No card for null; the next card is small.
    show(part, removed, box, world) {
      card.hidden = part === null;
      if (part === null) {
        setLarge(false);
        shown = null;
        return;
      }
      card.setAttribute('aria-label', `Card of ${part.label}`);
      content.replaceChildren(cardHead(part, removed, box, world), cardSections(part, removed, world));
      if (shown !== part.name) body.scrollTop = 0;
      shown = part.name;
    },
    isLarge: large,
    makeSmall() {
      setLarge(false);
      onSize(false);
    },
    // The width of the stage right of the small card, 390 px; else 0 (12b).
    room: () => (card.hidden || large() ? 0 : stage.clientWidth - card.offsetLeft),
  };
}
// The button `Share position` of the modes `file` and `shared` (12f,
// D168): it copies the address (with the key in a shared page, 14e). The
// tip hides after 6 seconds. The local page has `sendshare.js` in its
// place (D335).

function startShare(button, tip, position, mode) {
  let timer = null;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { tip.hidden = true; }, 6000);
  };
  button.addEventListener('click', () => {
    const copied = fullAddress(position());
    const who = mode === 'shared'
      ? ' Each person who has this link can open the map.'
      : ' Each person who can open this page opens it at this position.';
    const done = [element('strong', null, 'Link copied.'), who];
    const failed = [element('div', null, 'The browser did not copy the link. Copy it from here.'), element('code', 'tip-command', copied)];
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show(done), () => show(failed));
  });
}
// The shared page (14e): it reads the key after `#`, fetches and unlocks
// the bytes, and draws the snapshot; else one message of 14e. Only the
// view of the share service holds this file (D335).

// The messages of a shared page (14e, "The messages"). The service writes
// `not-found` and `stopped` with the same words on its own pages.
const SHARE_MESSAGES = {
  'no-key': 'This link is not complete: the key after # is missing, so the map cannot be opened. Ask the person who shared it for the complete link.',
  'wrong-key': 'This link is not correct: its key does not open this map, or the data is damaged. Ask the person who shared it for the complete link.',
  'not-found': 'This shared map does not exist. Its link may have stopped, or the person who shared it deleted it.',
  stopped: 'This shared link stopped on <date> UTC. The person who shared it can share the map again.',
  'no-feature': 'This browser cannot open a shared map. It needs the Web Crypto API and DecompressionStream with deflate-raw: Chrome or Edge 103, Firefox 113, Safari 16.4, or a newer version.',
  'no-network': 'The map could not be loaded. Check the network, then load the page again.',
  'service-error': 'The share service had an error. Load the page again later.',
  'unknown-format': 'This map has a format that this page does not know. Load the page again; if the message stays, report it.',
};

// The value of the first item `k=` after `#`, or null.
function keyOfAddress() {
  const text = addressText();
  if (text === null) return null;
  const item = text.split('&').find((part) => part.startsWith('k='));
  return item === undefined ? null : item.slice(2);
}

// Shows a message of 14e on the page of an error, and stops.
class ShareStop extends Error {}
function stopWith(name, date) {
  const error = new ShareStop(name);
  error.date = date;
  return error;
}

// The date of `expires` of a JSON error `410`, as `YYYY-MM-DD` (UTC).
async function stoppedDate(response) {
  try {
    const body = await response.json();
    const expires = body && body.error && body.error.expires;
    return typeof expires === 'string' && /^\d{4}-\d{2}-\d{2}T/.test(expires) ? expires.slice(0, 10) : null;
  } catch (error) {
    return null;
  }
}

// The steps 2 to 5 of 14e: the snapshot of the link, with the stop date of
// the answer, or a `ShareStop`.
async function loadShare() {
  if (!lockFeatures() || typeof fetch !== 'function') throw stopWith('no-feature');
  const keyText = keyOfAddress();
  if (keyText === null) throw stopWith('no-key');
  const key = keyFromText(keyText);
  if (key === null) throw stopWith('wrong-key');
  const id = window.location.pathname.split('/').pop();
  let response;
  try {
    response = await fetch(`${SHARES_ROUTE}${id}`, { cache: 'no-store', credentials: 'omit' });
  } catch (error) {
    throw stopWith('no-network');
  }
  if (response.status === 404) throw stopWith('not-found');
  if (response.status === 410) {
    const date = await stoppedDate(response);
    throw date === null ? stopWith('service-error') : stopWith('stopped', date);
  }
  if (response.status !== 200) throw stopWith('service-error');
  let locked;
  try {
    locked = new Uint8Array(await response.arrayBuffer());
  } catch (error) {
    throw stopWith('no-network');
  }
  let data;
  try {
    const plain = await unlock(locked, key);
    data = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(plain));
  } catch (error) {
    throw stopWith('wrong-key');
  }
  if (!knownSnapshot(data)) throw stopWith('unknown-format');
  // The view of the service always uses the mode `shared` (12a).
  data.mode = 'shared';
  data.stops = response.headers.get('ikarita-Expires');
  return { data, keyText };
}

// The start of the view of the share service (`main.js`). A shared link
// has no data block (14e); the live map of the site has one (16a).
async function startPage() {
  if (byId('ikarita-data') !== null) {
    startData();
    return;
  }
  let loaded;
  try {
    loaded = await loadShare();
  } catch (error) {
    const name = error instanceof ShareStop ? error.message : 'service-error';
    showError(SHARE_MESSAGES[name].replace('<date>', error.date || ''));
    return;
  }
  keepAddressKey(loaded.keyText);
  startMap(loaded.data);
}
// The page: the position, the actions that change it, and the start
// (12f). Each change goes through `go`, which draws each area.

// The switch of the ground (12g): `data-ground`, kept when the browser can.
function startGround() {
  const root = document.documentElement;
  const buttons = [...document.querySelectorAll('#ground button')];
  const show = () => buttons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.ground === root.dataset.ground)));
  for (const button of buttons) {
    button.addEventListener('click', () => {
      root.dataset.ground = button.dataset.ground;
      keep('ikarita.ground', button.dataset.ground);
      show();
    });
  }
  show();
}

function startMap(data) {
  // First: the list gives some parts the path of their code (12d).
  const models = { plain: treeModel(data, false), change: treeModel(data, true) };
  // The folders are parts of the page with the role `folder` (20a); the
  // tree keeps the parts of the map data (12d).
  const held = new Map(data.folders.flatMap((folder) => folder.items.map((item) => [item, folder.name])));
  for (const level of data.levels) {
    for (const place of level.open && level.open.startsWith('dir:') ? level.places.boxes : []) {
      if (place.removed && place.band === 'code' && !held.has(place.part)) held.set(place.part, level.open);
    }
  }
  const lift = (part) => [part.name, held.has(part.name) ? { ...part, parent: held.get(part.name) } : part];
  const folders = data.folders.map((folder) => folderPart(folder.name, folder.label, folder.holder, folder.path, { folder }));
  const quiet = new Map(quietParts(data.levels, models.plain));
  const parts = new Map([...data.now.parts.map(lift), ...quiet, ...folders]);
  const change = readChange(data);
  const removed = new Map((change ? change.removedParts : []).map(lift));
  const counts = new Map(data.change ? data.change.folders.map((item) => [item.folder, item]) : []);
  const drawn = new Map([...parts, ...removed]);
  const levels = new Map(data.levels.map((level) => [level.open ?? '', level]));
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'facts', 'size', 'legend'].map(byId), cardSized);
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null };
  const inChange = () => state.view === 'change';
  const address = () => canonical(state, data.homeOpen);
  let impact = null;
  let pendingFit = false;
  let hovered = null;
  // The box that the last click opened: Escape goes back to it (D243).
  let clicked = null;

  const levelOf = (open) => levels.get(open ?? '');
  // A removed part shows at the box of its highest removed ancestor (12f).
  function removedPlace(name) {
    let part = removed.get(name);
    while (removed.has(part.parent)) part = removed.get(part.parent);
    return { open: levelOf(part.parent) ? part.parent : null, box: part.name };
  }
  const map = {
    homeOpen: data.homeOpen,
    isPart: (name) => parts.has(name),
    isRemoved: (name) => removed.has(name),
    hasLevel: (name) => levels.has(name),
    levelOf: (name) => parts.get(name).parent,
    removedPlace,
    inFolder: (open, name) => {
      if (!held.has(name)) return false;
      for (let up = drawn.get(name).parent; up !== null; up = parts.get(up).parent) if (up === open) return true;
      return open === null;
    },
    onLevel: (open, name, view) => Boolean(levelOf(open)) && (name === open
      || quietPlaces(levelOf(open).places, models.plain).some((place) => place.part === name)
      || levelOf(open).places.boxes.some((place) => place.part === name && (view === 'change' || !place.changeOnly))),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, levelOf(state.open).places);
  }

  // The mark of a row of the tree (12c, "The marks in the tree").
  function treeMark(name) {
    const item = inChange() && change ? change.part(name) : null;
    const kind = item && item.change ? item.change : (inChange() && removed.has(name) && 'removed');
    if (CHANGE_MARKS[kind] && kind !== 'may-be-affected') {
      return { ...CHANGE_MARKS[kind], sign: CHANGE_MARKS[kind].word[0], light: false };
    }
    if (item && item.changedInside) return { cls: 'm-changed', word: CHANGED_INSIDE, sign: '~', light: true };
    const mark = state.view === 'impact' && impact ? impact.boxes.get(name) : null;
    return mark && { cls: mark.uses ? 'i-uses' : 'i-usedby', word: impactWord(mark), sign: mark.uses ? '▼' : '▲', light: !mark.direct };
  }

  const focusBox = (name) => boxesOf(svg, name).slice(0, 1).forEach((box) => box.focus());
  const select = (name) => go({ ...state, sel: name });
  const through = (name) => onlyFolder(name, levels, parts, inChange());
  // A click on a box goes through each folder that is the only content
  // (D243); a step of the path opens `exact`ly that part.
  function openLevel(name, keyboard, exact) {
    if (!levelOf(name)) return;
    let open = name;
    while (!exact && through(open) !== null) open = through(open);
    go({ ...state, open, sel: null }, { clicked: name });
    if (keyboard) focusBox(open);
  }
  // Escape goes back to the clicked box, else to the highest box that a
  // click goes through to the open part.
  function boxAbove() {
    if (clicked !== null) return clicked;
    let box = state.open;
    const parent = () => (parts.get(box) || { parent: null }).parent;
    while (parent() !== null && parent() !== data.homeOpen && through(parent()) === box) box = parent();
    return box;
  }
  // The level of a part, with the part selected (12d).
  function showPart(name) {
    const { places } = levelOf(state.open);
    const shown = [...places.boxes, ...quietPlaces(places, models.plain)];
    // An item of a picture with frames, or a quiet box, is selected there.
    if (name === state.open || shown.some((place) => place.part === name && !place.changeOnly && (place.look || !place.band))) select(name);
    else if (removed.has(name)) go({ ...state, open: removedPlace(name).open, sel: removedPlace(name).box });
    else go({ ...state, open: parts.get(name).parent, sel: name });
  }
  const levelOne = () => go({ ...state, open: null, sel: null });

  const world = {
    get view() { return state.view; },
    nodes: models.plain.nodes,
    parts, removed, levels, change, links, relations: data.now.relations, compared: data.compared,
    ages: new Map(data.ages.map((age) => [age.part, age])),
    limits: limitsOf(data.now.notLookedFor, models.plain, parts),
    leftOut: (data.now.leftOut || []).reduce((all, item) => all.set(item.app, [...(all.get(item.app) || []), item]), new Map()),
    // A related part in the card: its box in the view, else the part (12e).
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
  };
  // The new description of a part after a Save (29c): in the data, in the
  // snapshot that `Share` sends, on its box and in the count of its
  // picture.
  function describe(name, description) {
    const sent = JSON.parse(dataText());
    const part = parts.get(name);
    const first = !part.description && isCode(part) && !hasFacts(part);
    for (const { now, levels: all } of [data, sent]) {
      now.parts.find((item) => item.name === name).description = description;
      for (const { data: level } of all) if (first && level.parts.includes(name)) level.facts.noDescription -= 1;
    }
    part.description = description;
    savedData = JSON.stringify(sent);
    drawMap(false);
    showSelection(svg, state.sel, state.view !== 'impact');
  }
  // Only the local server gives the edit of a description (`edit.js`, 29c,
  // D526).
  const editor = globalThis.ikaritaEditor;
  world.edit = editor && data.served
    ? editor({ element, describe }, data, () => go({ ...state }, { replace: true })) : (part, texts) => texts;
  const tree = makeTree(byId('aside'), {
    models, removed, open: openLevel, markOf: treeMark,
    isBox: (key) => quiet.has(key) || (levels.has(key) && key.startsWith('dir:')),
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), inChange()) > 0,
    light: (name, on) => {
      lightPart(svg, name, on);
      hovered = on ? name : null;
    },
  });
  const pathActions = { go: (name, keyboard) => (name === null ? levelOne() : openLevel(name, keyboard, true)), keep: () => select(null) };

  function drawMap(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement && document.activeElement.closest ? document.activeElement.closest('.box') : null;
    const texts = level.places.path.map((item) => pathLabel(item, drawn, data.repository));
    drawLevel(svg, { level, model: models.plain, parts: drawn, levels, relations: data.now.relations, view: state.view, counts, texts, open: openLevel, go: pathActions.go }, entering);
    document.title = `ikarita — ${texts.join(' › ')}`;
    // A part that the view does not show is not selected (12f).
    if (state.sel !== null && boxesOf(svg, state.sel).length === 0) state.sel = null;
    if (inChange()) {
      const marks = changeMarks(change, level, parts, levels);
      for (const { part } of quietPlaces(level.places, models.plain)) marks.boxes.set(part, quietMark(models.plain.nodes.get(part), models.plain.nodes));
      paintChange(svg, marks, frameOf(level.places, true));
    }
    drawFacts();
    showLegendFor();
    const picture = pictureOf(placesOf(level, inChange()), inChange());
    camera.setPicture(picture.width, picture.height);
    if (focused) focusBox(focused.dataset.part);
    if (hovered !== null) lightPart(svg, hovered, true);
  }

  function drawFacts() {
    showFacts(byId('facts'), levelOf(state.open), [legendButton], data.now.notRead || [], parts);
  }

  // The selected box shows left of the small card (12b, "Showing a box").
  function showSelectedBox() {
    const box = state.sel === null || card.isLarge() ? null : boxesOf(svg, state.sel)[0];
    if (box) revealBox(stage, box, camera, card.room());
  }
  // The fit waits while the card is large (12b, 12e).
  function fit() {
    pendingFit = card.isLarge();
    if (pendingFit) return;
    camera.fit(showSelectedBox);
  }
  function cardSized(large) {
    if (large && !legend.hidden) legendButton.click();
    else if (!large && pendingFit) fit();
    else if (!large) showSelectedBox();
  }

  // Each change of the position. `how`: { notices, replace (the same entry
  // of the history), first (the start) }.
  function go(next, how = {}) {
    const level = next.open !== state.open || how.first;
    const view = next.view !== state.view;
    const chosen = next.sel !== state.sel;
    const before = level || view ? motionBefore(svg) : null;
    Object.assign(state, next);
    if (level) clicked = how.clicked || null;
    if (level || view) drawMap(level && !how.first);
    showTabs(state.view);
    impact = state.view === 'impact' && state.sel !== null ? impactMarks(levelOf(state.open), state.sel) : null;
    if (state.view === 'impact') paintImpact(svg, impact);
    showSelection(svg, state.sel, state.view !== 'impact');
    showNote(note, data, change, state, how.notices || [], impact, state.sel === null ? '' : drawn.get(state.sel).label);
    tree.show({ ...state });
    showPath(byId('path'), data, parts, state.open, pathActions, level && !how.first);
    card.show(state.sel === null ? null : drawn.get(state.sel), removed.has(state.sel), boxesOf(svg, state.sel)[0], world);
    if (level && !how.first) byId('live').textContent = levelWords(data, parts, levelOf(state.open), state.open);
    // At the automatic fit, a new view and a card that opens or closes fit
    // again (12b, "The fit"; D171, D326).
    if (level || (view && camera.isAutomatic()) || camera.roomChanged()) fit();
    else if (chosen) showSelectedBox();
    writeAddress(address(), !how.replace && (level || view));
    if (view && !level) motionAfter(svg, before);
  }

  // The start, Back, Forward and a new text after `#`: the position of the
  // address, else `start` (12f, "Home and the start").
  function readAddress(first) {
    const text = addressText();
    // The second event of one move, after the page wrote the address.
    if (!first && text === address()) return;
    // A shared page starts at the position of the address only (12f).
    const start = data.mode === 'shared' ? '' : data.start;
    const { position, notices } = resolvePosition(readText(text === null ? start : text), map);
    go(position, { notices, replace: true, first });
  }

  // Escape: the first step that applies (12f, "The keys").
  function escape() {
    if (!legend.hidden) legendButton.click();
    else if (card.isLarge()) card.makeSmall();
    else if (state.sel !== null) select(null);
    else if (state.open !== null) {
      const before = boxAbove();
      const parent = parts.get(before) ? parts.get(before).parent : null;
      go({ ...state, open: levelOf(parent) ? parent : null, sel: null });
      focusBox(before);
    } else if (camera.isActive()) camera.release();
  }

  const toggle = (box) => select(state.sel === box.dataset.part ? null : box.dataset.part);
  let first = null; // A double click opens the box of its first click, also when the fit moved it (D326).
  svg.addEventListener('click', (event) => {
    const box = event.target.closest('.box');
    if (event.detail === 2 && first) return openLevel(first);
    if ((first = box && box.dataset.part)) toggle(box);
  });
  svg.addEventListener('keydown', (event) => {
    const box = event.target.closest('.box');
    if (box && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggle(box);
    }
  });
  const light = (on) => (event) => {
    const box = event.target.closest && event.target.closest('.box');
    if (box && !(event.relatedTarget && box.contains(event.relatedTarget))) {
      lightPart(svg, box.dataset.part, on);
      tree.markFromMap(box.dataset.part, on);
      hovered = on ? box.dataset.part : null;
      if (on && event.type === 'focusin' && box.matches(':focus-visible')) revealBox(stage, box, camera, card.room());
    }
  };
  onHover(svg, light);
  followDrag(svg, camera, () => select(null));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !event.defaultPrevented) escape();
  });
  byId('home').addEventListener('click', (event) => {
    event.preventDefault();
    go({ view: 'structure', open: data.homeOpen, sel: null });
  });
  byId('smaller').addEventListener('click', () => camera.scaleAtCentre(0.8));
  byId('larger').addEventListener('click', () => camera.scaleAtCentre(1.25));
  byId('fit').addEventListener('click', fit);
  // A new window size fits again only at the automatic fit (D171).
  window.addEventListener('resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  window.addEventListener('popstate', () => readAddress(false));
  window.addEventListener('hashchange', () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  // `sendshare.js` in a local page, else `copy.js` (D335).
  startShare(byId('share'), byId('tip'), address, data.mode);
  svg.hidden = false;
  byId('size').hidden = false;
  readAddress(true);
}

startGround();
// `start.js` in a page of the tool, `shared.js` in the view of the share
// service (D335).
startPage();
})();
