/* ikarita 0.1.0-alpha.3 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
"use strict";
(function () {
// The DOM helpers (12a, "What the page is"). Each text of the data enters
// the page as a text node or as the value of an attribute; the script
// never writes HTML, and it sets a size only through the CSSOM.

// The namespace of SVG elements: a name, not an address to load.
const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

// Appends text, nodes and lists of them; null, undefined and false add
// nothing.
function append(node, content) {
  if (content === undefined || content === null || content === false) return;
  if (Array.isArray(content)) {
    for (const item of content) append(node, item);
    return;
  }
  if (typeof content === 'string' || typeof content === 'number') {
    node.appendChild(document.createTextNode(String(content)));
    return;
  }
  node.appendChild(content);
}

// An HTML element with its class, its content and its attributes.
function element(tag, className, content, attributes) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  for (const [key, value] of Object.entries(attributes || {})) node.setAttribute(key, String(value));
  append(node, content);
  return node;
}

// An SVG element with its attributes and its content.
function svgElement(tag, attributes, content) {
  const node = document.createElementNS(SVG_NAMESPACE, tag);
  for (const [key, value] of Object.entries(attributes || {})) {
    node.setAttribute(key, String(value));
  }
  append(node, content);
  return node;
}

// `1 part`, `2 parts`.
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
  const x = Array.from(a, (c) => c.codePointAt(0));
  const y = Array.from(b, (c) => c.codePointAt(0));
  for (let i = 0; i < x.length && i < y.length; i += 1) {
    if (x[i] !== y[i]) return x[i] - y[i];
  }
  return x.length - y.length;
}
// The words of the page (02a, 02b, 12b, 12e): the machine values of the
// map data become words only in the views.

const KIND_WORDS = {
  crate: 'crate',
  module: 'module',
  'go-module': 'Go module',
  'go-package': 'Go package',
  d1: 'D1 database',
  r2: 'R2 bucket',
  kv: 'KV namespace',
  queue: 'queue',
  'durable-object': 'Durable Object',
};

const DATA_STORES = new Set(['d1', 'r2', 'kv', 'queue', 'durable-object']);

const OUTPUT_WORDS = {
  library: 'library',
  binary: 'binary',
  worker: 'Worker',
  'desktop-app': 'desktop app',
};

// The interface types of the entry points, in the order of their badges.
const INTERFACE_BADGES = [
  ['rest', 'REST'],
  ['mcp', 'MCP'],
  ['utcp', 'UTCP'],
  ['cli', 'CLI'],
  ['worker', 'Worker'],
  ['desktop', 'Desktop'],
];

const FACT_WORDS = {
  binding: 'binding',
  'database-name': 'database name',
  'bucket-name': 'bucket name',
  'queue-name': 'queue name',
  'class-name': 'class name',
  'defined-in': 'defined in',
  'script-name': 'script name',
  environment: 'environment',
  producer: 'producer',
  consumer: 'consumer',
  worker: 'Worker',
  'wrangler-file': 'Wrangler file',
};

const FOUND_WORDS = {
  'cargo-dependency': 'Cargo dependency',
  'go-import': 'Go import',
  'use-line': '`use` line',
  path: 'path in the code',
};

function kindWord(part) {
  return KIND_WORDS[part.kind] || part.kind;
}

function isDataStore(part) {
  return DATA_STORES.has(part.kind);
}

function outputWords(part) {
  return part.outputs.map((output) => OUTPUT_WORDS[output] || output);
}

// The badges of a code part: one for each interface type of its entry
// points, in their order, then `Page` when it has pages (D33, D111).
function badgeWords(part) {
  const found = new Set(part.entryPoints.map((entry) => entry.interface));
  const words = INTERFACE_BADGES.filter(([value]) => found.has(value)).map(([, word]) => word);
  if (part.pages.length > 0) words.push('Page');
  return words;
}

// The facts of a data store, each as a word and a value.
function storeFacts(part) {
  return part.facts.map((fact) => [FACT_WORDS[fact.name] || fact.name, fact.value]);
}

// How a line was found (12e): the words of the items of `found` of
// `direct`, each word one time, then the relations of parts inside.
// `direct` is the relation of `now.relations` that the line points to by
// its index (14a), or null.
function foundWords(line, direct) {
  const words = [];
  for (const item of direct ? direct.found : []) {
    const word = item.fact === 'binding'
      ? (item.name === null ? 'binding' : `binding \`${item.name}\``)
      : FOUND_WORDS[item.fact] || item.fact;
    if (!words.includes(word)) words.push(word);
  }
  let text = words.join(', ');
  if (line.insideCount > 0) {
    const inside = line.insideCount === 1
      ? '1 relation of a part inside'
      : `${line.insideCount} relations of parts inside`;
    text = direct ? `${text}, and ${inside}` : inside;
  }
  return text;
}
// The marks of the views (12c): which box and which line of a level has
// which mark. The change view takes its marks from the change data that
// the tool calculated (07c); the impact view runs the walk of 07d when the
// reader selects a part. This file holds no DOM code.

// The change marks: the class, the sign and the word (12c, "The marks").
const CHANGE_MARKS = {
  new: { cls: 'm-new', word: '+ new' },
  changed: { cls: 'm-changed', word: '~ changed' },
  removed: { cls: 'm-removed', word: '− removed' },
  'may-be-affected': { cls: 'm-affected', word: '! may be affected' },
};
const CHANGED_INSIDE = '~ changed inside';
const NOT_UPDATED = 'description not updated';

// The summary of the change view: the key of `counts`, the class, the sign
// and the word of each count, in their order (12c, "The change view").
const SUMMARY = [
  ['new', 'm-new', '+', 'new'],
  ['changed', 'm-changed', '~', 'changed'],
  ['removed', 'm-removed', '−', 'removed'],
  ['mayBeAffected', 'm-affected', '!', 'may be affected'],
];

// The impact marks (12c, "The impact view").
const USED_BY = '▲ used by';
const USES = '▼ uses';

// The change data in maps: the change of a part, the change of a level,
// and the removed parts. Null with no change data.
function readChange(data) {
  if (!data.change) return null;
  const parts = new Map(data.change.parts.map((item) => [item.part, item]));
  const levels = new Map(data.change.levels.map((item) => [item.open === null ? '' : item.open, item]));
  return {
    part: (name) => parts.get(name) || null,
    level: (open) => levels.get(open === null ? '' : open) || null,
    removedParts: data.change.removedParts,
  };
}

// The mark of a part on a level, as { cls, word, stale }, or null.
function changeMark(change, levelChange, name) {
  const box = levelChange ? levelChange.boxes.find((item) => item.part === name) : null;
  if (!box || !CHANGE_MARKS[box.mark]) return null;
  const mark = { ...CHANGE_MARKS[box.mark], stale: false };
  const part = change.part(name);
  if (box.mark === 'changed' && part && part.change !== 'changed') mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part && part.descriptionNotUpdated) mark.stale = true;
  return mark;
}

// The level on which the open part is a box: the level of its parent,
// else of the parent of its parent, up to level 1 (12c: the box of the
// open part has the mark of its box on the level above).
function levelAbove(name, parts, levels) {
  const self = parts.get(name);
  let parent = self ? self.parent : null;
  for (;;) {
    const level = levels.get(parent === null ? '' : parent);
    if (level && level.places.boxes.some((place) => place.part === name)) return level;
    if (parent === null) return null;
    const part = parts.get(parent);
    parent = part ? part.parent : null;
  }
}

// The marks of the change view on one level: { boxes, lines, open }, with
// the boxes and the lines by key, and the mark of the box of the open part.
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
// (uses) or against the lines (used by); the seeds are taken out (07d).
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

// The marks of the impact view on one level for the selected part (07d):
// { seeds, boxes, lines }, or null when the part is not a box of now of
// the level and not the open part. A mark is { uses, direct }.
function impactMarks(level, selected) {
  const places = level.places;
  const now = places.boxes.filter((place) => !place.changeOnly);
  let seeds;
  if (selected !== null && selected === level.data.open) {
    seeds = now.filter((place) => place.band === 'code' || place.band === 'store')
      .map((place) => place.part);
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
    let mark = null;
    if (own.has(line.from) && own.has(line.to)) mark = null;
    else if (own.has(line.from)) mark = { uses: true, direct: true };
    else if (own.has(line.to)) mark = { uses: false, direct: true };
    else if (usedBy.has(line.from) && usedBy.has(line.to)) mark = { uses: false, direct: false };
    else if (uses.has(line.from) && uses.has(line.to)) mark = { uses: true, direct: false };
    if (mark) marks.set(lineKey(line.from, line.to), mark);
  }
  return { seeds: own, boxes, lines: marks };
}

// The word of an impact mark on a box: `▲ used by · direct`.
function impactWord(mark) {
  return `${mark.uses ? USES : USED_BY} · ${mark.direct ? 'direct' : 'indirect'}`;
}

// The words of the compared point (13a, "The words"), from `compared` and
// `uncommitted` of the snapshot (14a).
function comparedWords(compared, uncommitted) {
  const short = compared.commit ? compared.commit.slice(0, 7) : '';
  let words;
  if (compared.case === 'look') {
    words = `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`;
  } else if (compared.case === 'parent') {
    words = `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`;
  } else if (compared.case === 'since') {
    words = `Compared with ${short} (--since ${compared.since}).`;
  } else if (compared.case === 'first-commit') {
    return 'Nothing to compare: HEAD is the first commit.';
  } else if (compared.case === 'shallow') {
    return 'Nothing to compare: the parent of HEAD is not in this clone (a shallow clone).';
  } else if (compared.case === 'no-commit') {
    return 'Nothing to compare: the repository has no commit yet.';
  } else {
    return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  }
  if (uncommitted) words += ' The map of now includes changes that are not committed.';
  return words;
}

// The tooltip of the words: the full commit and the time of the case.
function comparedTitle(compared) {
  if (!compared.commit) return '';
  return compared.time ? `${compared.commit} · ${compared.time}` : compared.commit;
}
// The data inside the page (12a, "The data inside the page"): the
// snapshot in its block, and the page of an error when it cannot be read.

// The versions of the documents that this view knows (14a).
const SNAPSHOT_VERSION = 2;
const MAP_FORMAT = 1;

// True when the view knows the values `snapshot` and `now.format` of a
// snapshot (14a, "The encoding"; 14e, step 5).
function knownSnapshot(data) {
  return Boolean(data && data.snapshot === SNAPSHOT_VERSION && data.now && data.now.format === MAP_FORMAT);
}

// The snapshot of the block, or null when it cannot be parsed or has a
// version that this view does not know.
function readData() {
  const block = document.getElementById('ikarita-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch (error) {
    return null;
  }
}

// The page of an error (12a): the three areas stay; the bar keeps the
// name and the switch of the ground; the aside stays, empty; the message
// fills the stage.
function showError(message) {
  document.getElementById('main').classList.remove('no-aside');
  document.getElementById('aside').hidden = false;
  document.getElementById('note').hidden = true;
  // The attribute, not the property: an SVG element has no `hidden`.
  for (const id of ['map', 'title', 'facts', 'size', 'parts', 'path', 'views', 'share']) {
    document.getElementById(id).setAttribute('hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  box.setAttribute('role', 'alert');
  document.getElementById('stage').appendChild(box);
}
// The unlock of a shared snapshot (14d, "The steps of the view"): the
// steps 1 to 4, in one function that the shared page (14e) and the test
// page of the lock call. Each failure is one error, `wrong-key` (14e):
// the view cannot tell a wrong key from damaged data.

// The magic and version of the layout: `IKS1`, also the additional
// authenticated data.
const LOCK_MAGIC = [0x49, 0x4b, 0x53, 0x31];
// The magic and the nonce; the smallest valid locked item (no
// ciphertext); the largest plain text, 32 MiB.
const LOCK_HEADER = 16;
const LOCK_SMALLEST = 32;
const LOCK_LARGEST_PLAIN = 33554432;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

function lockFailure() {
  return new Error('wrong-key');
}

// True when the browser has each feature of the unlock (14d, "What the
// browser needs"). `crypto.subtle` exists only in a secure context (a
// page over TLS, or a page of the local computer).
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

// The bytes of a text of base64url with no padding (RFC 4648, section 5),
// or null for each other text, also when the unused bits of the last
// character are not zero. Its own code: no `Uint8Array.fromBase64` (14d).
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
// stops when the output becomes larger than 32 MiB (14d, step 4). It
// reads the stream with its own code: no `Response.bytes()` (14d).
async function inflateRaw(compressed) {
  const stream = new DecompressionStream('deflate-raw');
  const writer = stream.writable.getWriter();
  // A damaged input makes the write and the close fail; the read below
  // gives that failure.
  writer.write(compressed).catch(() => {});
  writer.close().catch(() => {});
  const reader = stream.readable.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    size += value.length;
    if (size > LOCK_LARGEST_PLAIN) {
      reader.cancel().catch(() => {});
      throw lockFailure();
    }
    chunks.push(value);
  }
  const plain = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) {
    plain.set(chunk, at);
    at += chunk.length;
  }
  return plain;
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
// The shape of each kind (12b, "The shape of each kind"): a path in the
// coordinates of the box, and the extra line of the shape. The shape is a
// symbol of the kind (D29, D98).

function roundedRectangle(w, h, r) {
  return `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}`
    + `H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
}

// { path, extra } of a kind; `extra` is null for a kind with no extra line.
function shapeOf(kind, w, h) {
  if (kind === 'crate') return { path: roundedRectangle(w, h, 11), extra: null };
  if (kind === 'module') return { path: roundedRectangle(w, h, 2.5), extra: null };
  if (kind === 'go-module') {
    return { path: `M12 0H${w - 12}L${w} 12V${h - 12}L${w - 12} ${h}H12L0 ${h - 12}V12Z`, extra: null };
  }
  if (kind === 'go-package') {
    return { path: `M0 0H${w - 15}L${w} 15V${h}H0Z`, extra: `M${w - 15} 0V15H${w}` };
  }
  const r = h < 70 ? 5 : 8;
  return {
    path: `M0 ${r}A${w / 2} ${r} 0 0 1 ${w} ${r}V${h - r}A${w / 2} ${r} 0 0 1 0 ${h - r}Z`,
    extra: `M0 ${r}A${w / 2} ${r} 0 0 0 ${w} ${r}`,
  };
}

// The arrow head: a triangle with its tip at the arrow point (12b).
function arrowHead(arrow) {
  const { x, y, direction } = arrow;
  if (direction === 'down') return `M${x} ${y}l-4.2 -7.5h8.4Z`;
  if (direction === 'up') return `M${x} ${y}l-4.2 7.5h8.4Z`;
  return `M${x} ${y}l-7.5 -4.2v8.4Z`;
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

// The links of the snapshot; a base of another form is null.
function readLinks(data) {
  const links = data.codeLinks || {};
  const base = (text) => (CODE_BASE.test(text) ? text : null);
  return { now: base(links.now), before: base(links.before), notCommitted: new Set(links.notCommitted || []) };
}

// A place: `<path>:<line>` or `<path>`, a link only when the links give
// the address of that exact place. A place of the compared map
// (`before`) has no test of `notCommitted` (D146).
function placeNode(links, place, before) {
  const text = place.line === null ? place.path : `${place.path}:${place.line}`;
  const base = before ? links.before : links.now;
  if (base === null || (!before && links.notCommitted.has(place.path))) return element('span', 'place', text);
  const path = place.path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/');
  const href = `${base}${path}${place.line === null ? '' : `#L${place.line}`}`;
  return element('a', 'place link', text, { href, target: '_blank', rel: 'noopener noreferrer' });
}

// A doc comment as plain text: an empty line starts a paragraph, other
// line ends are spaces, a fence of ``` or ~~~ starts or ends a block as
// it is, and a text between backticks is code. No other markdown.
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

// The words of the age of a description (13b), or null.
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
// The position (12f): the view, the open part and the selected part as
// text after `#`; the steps that read a text, the canonical text, and the
// address with the history of the browser.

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

// The steps of "From a position to what the page shows". `map` gives
// homeOpen, isPart, isRemoved, hasLevel, levelOf (of a part: its parent),
// removedPlace (its level of now and its box there) and onLevel (a box
// on a level in a view, or the open part). Gives the position and the
// notices.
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
    else notices.push(`The position names a part that was removed: ${name}. The page shows the level that contained it.`);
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
    if (name === undefined && !map.onLevel(open, chosen, view)) {
      open = map.isRemoved(chosen) ? map.removedPlace(chosen).open : map.levelOf(chosen);
    }
    if (map.onLevel(open, chosen, view)) sel = chosen;
    else notices.push(`The position names a part that is not on this level: ${chosen}.`);
  }
  return { position: { view, open, sel }, notices };
}

// The item `k=<key>` of a shared page (12f, "The address and the
// history"): always first after `#`; '' in the other modes.
let addressKey = '';

function keepAddressKey(keyText) {
  addressKey = `k=${keyText}`;
}

// The text after the first `#` of the address, or null with no `#`
// (`location.hash` is empty also for an address that ends with `#`). In a
// shared page, without its first item `k=<key>`.
function addressText() {
  const href = window.location.href;
  if (!href.includes('#')) return null;
  const text = href.slice(href.indexOf('#') + 1);
  if (addressKey === '' || (text !== addressKey && !text.startsWith(`${addressKey}&`))) return text;
  return text.slice(addressKey.length + 1);
}

// The text after `#` of the address of a position: `k=<key>`, then `&`
// when the position is not empty, then its text, in a shared page.
function addressOf(text) {
  if (addressKey === '') return text;
  return text === '' ? addressKey : `${addressKey}&${text}`;
}

// The complete address of the page at a position.
function fullAddress(text) {
  return `${window.location.href.split('#')[0]}#${addressOf(text)}`;
}

// True when the page is in a frame (12b, "The map in a frame"). The
// comparison of the two windows is allowed also with a frame of another
// origin; the `try` keeps the page safe if a browser refuses it.
function inFrame() {
  try {
    return window.self !== window.top;
  } catch (error) {
    return true;
  }
}

// Writes the canonical text: a new entry of the history, or the same
// entry; nothing when the address has it (12f). In a frame the address of
// home has no `#`: Chromium and WebKit scroll the page around the frame to
// it when the address gets an empty fragment (D169).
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
// The box of a part (12b, "The box of a part", "The box of an outside
// part", "The box of the open part and the frame"): its group, its shape,
// its text in a foreignObject, and its title.

// A word of a mark (12c), hidden with no mark: the word of the mark is the
// first item of line 1, and the word "description not updated" is a line
// under the description. Both are inside the box, where no line goes.
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// The text of a box of the level: the kind word with one chip for each
// output, the label, the description or the facts, and the badges with
// the count of the parts inside.
function levelText(part, ending) {
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      element('span', 'kind', kindWord(part)),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', 'label', part.label),
  ];
  if (isDataStore(part)) {
    const facts = [];
    storeFacts(part).forEach(([word, value], index) => {
      if (index > 0) facts.push(' · ');
      facts.push(`${word} `, element('code', null, value));
    });
    lines.push(element('div', 'summary', facts));
    return lines;
  }
  if (part.description) {
    lines.push(element('div', 'summary', withCode(part.description.summary)));
  } else {
    lines.push(element('div', 'summary none', 'no description in the code'));
  }
  lines.push(markWord('stale-word'));
  lines.push(element('div', 'l4', [
    element('span', 'badges', badgeWords(part).map((word) => element('span', 'badge', word))),
    ending,
  ]));
  return lines;
}

// The text of an outside box: the kind word with the chip `outside`, and
// the label.
function outsideText(part) {
  return [
    element('div', 'l1', [
      markWord('mark-word'),
      element('span', 'kind', kindWord(part)),
      element('span', 'chip outside-word', 'outside'),
    ]),
    element('div', 'label', part.label),
    markWord('stale-word'),
  ];
}

// The button `<n> inside ›`, which opens the part.
function insideButton(count, open) {
  const button = element('button', 'inside', [`${count} inside`, element('span', 'sign', '›')]);
  button.type = 'button';
  // Not a stop of Tab: the box is the stop (12f, "The order of Tab"); the
  // keyboard opens the part with the button `Open` of the card, or Enter
  // in the tree.
  button.tabIndex = -1;
  button.title = 'Open: show the parts inside';
  button.addEventListener('click', (event) => {
    event.stopPropagation();
    open();
  });
  button.addEventListener('dblclick', (event) => event.stopPropagation());
  return button;
}

// One box. `place` is its place; `look` says what it is:
// { outside, openCount (the box of the open part), insideCount, open }.
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part.kind, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (isDataStore(part)) classes.push('store');
  if (look.openCount !== null) classes.push('open-part');
  let label = `${kindWord(part)} ${part.label}`;
  if (look.openCount !== null) label += `, open, ${plural(look.openCount, 'part', 'parts')} inside`;
  const group = svgElement('g', {
    class: classes.join(' '),
    transform: `translate(${place.x} ${place.y})`,
    role: 'button',
    tabindex: 0,
    'aria-pressed': 'false',
    'aria-label': label,
    'data-label': label,
    'data-part': part.name,
  });
  if (look.frame) group.appendChild(look.frame);
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  let ending = null;
  if (look.openCount !== null) {
    ending = element('span', 'count', plural(look.openCount, 'part', 'parts'));
  } else if (look.insideCount > 0) {
    ending = insideButton(look.insideCount, look.open);
  }
  const text = element('div', 'text', look.outside ? outsideText(part) : levelText(part, ending));
  text.style.width = `${w}px`;
  text.style.height = `${h}px`;
  const holder = svgElement('foreignObject', { x: 0, y: 0, width: w, height: h });
  holder.appendChild(text);
  group.appendChild(holder);
  group.appendChild(svgElement('title', {}, `${kindWord(part)} ${part.label}`));
  return group;
}
// The drawing of one level (12b): the SVG with the group of the lines and
// the group of the boxes, from the places that the tool calculated. The
// page calculates no place and no route (D91).

// The key of a line: its two ends.
function lineKey(from, to) {
  return `${from}\n${to}`;
}

// The direct relation of a line of a level: `direct` is its index in
// `now.relations`, or null (14a).
function directOf(line, relations) {
  return line && line.direct !== null ? relations[line.direct] : null;
}

// The lines of one line of the level, with its look.
function lineGroup(place, line, parts, relations) {
  const from = parts.get(place.from);
  const to = parts.get(place.to);
  const exact = line ? line.exact : true;
  let title = `${from ? from.label : place.from} uses ${to ? to.label : place.to}`;
  if (place.removed) {
    title += ' — removed';
  } else {
    title += ` — ${exact ? 'exact' : 'approximate'}`;
    const how = line ? foundWords(line, directOf(line, relations)).split('`').join('') : '';
    if (how) title += `, ${how}`;
  }
  return svgElement('g', {
    class: exact ? 'line' : 'line approximate',
    'data-from': place.from,
    'data-to': place.to,
  }, [
    svgElement('title', {}, title),
    svgElement('path', { class: 'hit', d: place.path }),
    svgElement('path', { class: 'path', d: place.path }),
    svgElement('path', { class: 'head', d: arrowHead(place.arrow) }),
  ]);
}

// The number of parts inside a part, for its button `<n> inside ›`: the
// parts of now of its level, and in the change view the boxes of the
// bands `code` and `store` that the change view shows there (12b).
function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all) return inner.data.facts.parts;
  return inner.places.boxes.filter((place) => place.band === 'code' || place.band === 'store').length;
}

// The frame that a view draws, in the coordinates of the picture: its
// height is `frame.height` in the change view, else `frame.heightNow`.
function frameOf(places, all) {
  const frame = places.frame;
  if (!frame) return null;
  return { x: frame.x, y: frame.y, width: frame.width, height: all ? frame.height : frame.heightNow };
}

// The size of the picture that a view fits (12b, "The fit"; D171): the
// change view fits the whole picture; the structure view and the impact
// view leave out the room at the right and at the bottom that only the
// boxes of the change view and the frame of the change view take, so the
// fit leaves no empty band. The places do not change (D38, D92).
function pictureOf(places, all) {
  if (all) return { width: places.width, height: places.height };
  const extent = (only) => {
    const rects = places.boxes.filter((place) => !only || !place.changeOnly);
    if (places.openPart) rects.push(places.openPart);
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

// Draws the level in the SVG. `view` gives: the level ({ places, data }),
// the parts by name (with the removed parts), the levels by open part,
// the relations of now, the view (`structure`, `change` or `impact`) and
// the action `open`.
// Only the change view shows a box with `changeOnly` and a line with
// `removed` (12b, "The SVG").
function drawLevel(svg, view, entering) {
  const { level, parts, levels, relations } = view;
  const { places, data } = level;
  const all = view.view === 'change';
  // The line of the data at the same position as the line of the places
  // (14a): the two lists have the same length and order.
  const lines = svgElement('g', { class: 'lines' });
  places.lines.forEach((place, at) => {
    if (place.removed && !all) return;
    lines.appendChild(lineGroup(place, data.lines[at], parts, relations));
  });
  const shown = places.boxes.filter((place) => all || !place.changeOnly);
  const inFrame = shown.filter((place) => place.band === 'code' || place.band === 'store').length;
  const items = shown.map((place) => ({ place, open: false }));
  if (places.openPart) items.push({ place: places.openPart, open: true });
  items.sort((a, b) => a.place.y - b.place.y || a.place.x - b.place.x);
  const boxes = svgElement('g', { class: 'boxes' });
  for (const { place, open } of items) {
    const part = parts.get(place.part);
    if (!part) continue;
    const inner = levels.get(place.part);
    const look = {
      outside: !open && (place.band === 'uses-level' || place.band === 'used-by-level'),
      openCount: open ? inFrame : null,
      insideCount: open ? 0 : insideOf(inner, all),
      open: () => view.open(place.part),
      frame: null,
    };
    const frame = frameOf(places, all);
    if (open && frame) {
      look.frame = svgElement('rect', {
        class: 'frame',
        x: frame.x - place.x,
        y: frame.y - place.y,
        width: frame.width,
        height: frame.height,
      });
    }
    const group = boxGroup(place, part, look);
    if (!open && look.insideCount > 0) {
      group.addEventListener('dblclick', () => view.open(place.part));
    }
    boxes.appendChild(group);
  }
  if (entering) {
    lines.classList.add('entering');
    boxes.classList.add('entering');
  }
  svg.setAttribute('class', `map view-${view.view}`);
  svg.replaceChildren(lines, boxes);
}

// The boxes and the lines of a part on the drawing.
function boxesOf(svg, name) {
  return [...svg.querySelectorAll('.box')].filter((box) => box.dataset.part === name);
}

function linesOf(svg, name) {
  return [...svg.querySelectorAll('.line')]
    .filter((line) => line.dataset.from === name || line.dataset.to === name);
}

// Draws the lines last, so that they are above the other lines; the boxes
// stay above each line.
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

// The look of the selected part and of its lines (12b). In the impact
// view the lines of the selected part keep the look of their mark.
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
// The marks on the drawing (12c, "A mark on a box", "A mark on a line in
// the change view", "The impact view"): each mark sets classes on the
// group of a box or of a line, the word of the mark on a box, and the
// sign of a new or a removed line. The style gives the colours.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'seed', 'stale'];

// Removes each mark of the drawing.
function clearMarks(svg) {
  svg.classList.remove('has-focus');
  for (const node of svg.querySelectorAll('.box, .line')) node.classList.remove(...MARK_CLASSES);
  for (const word of svg.querySelectorAll('.mark-word, .stale-word')) {
    word.hidden = true;
    word.textContent = '';
  }
  // Only the signs of the lines: the button `<n> inside ›` has a sign too.
  for (const sign of svg.querySelectorAll('.line > .sign')) sign.remove();
  for (const box of svg.querySelectorAll('.box')) box.setAttribute('aria-label', box.dataset.label);
}

// One mark on a box: its classes, its word, and the word in its label.
// `mark` is { classes, word, stale }.
function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  const word = box.querySelector('.mark-word');
  word.textContent = mark.word;
  word.hidden = false;
  if (mark.stale) {
    box.classList.add('stale');
    const stale = box.querySelector('.stale-word');
    stale.textContent = NOT_UPDATED;
    stale.hidden = false;
  }
  box.setAttribute('aria-label', `${box.dataset.label}, ${mark.word}${mark.stale ? `, ${NOT_UPDATED}` : ''}`);
}

// The point of a path where the sign of its line goes: the half of its
// length, or the first of 0.4, 0.6, 0.3 and 0.7 that is not within 12
// points of the top or of the bottom of the frame (12c).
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

// The sign of a new or a removed line: a square of 14 × 14 points with the
// sign in its middle.
function addSign(line, text, frame) {
  const point = signPoint(line.querySelector('.path'), frame);
  line.appendChild(svgElement('g', { class: 'sign', 'aria-hidden': 'true' }, [
    svgElement('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgElement('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

// The marks of the change view. `frame` is the frame that the view draws
// (in the coordinates of the picture), or null.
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

// The marks of the impact view for the selected part; `impact` is the
// result of the walk, or null with no selected part.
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
// The fit, the size and the move of the picture (12b, "The fit, the size
// and the move"): only the viewBox of the SVG changes, never a place
// (D96). The scale k is the width of the stage in px divided by the
// width of the viewBox.

const SMALLEST = 0.25;
const LARGEST = 3;
const LARGEST_FIT = 1.2;

// `room` gives the room of the small card at the right of the stage, or
// 0 with no small card.
function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0 };
  // The top of the stage in the window at the last view, and whether a
  // fit was ever applied (the first layout).
  let top = stage.getBoundingClientRect().top;
  let fitted = false;
  // Whether the picture is still at the size and place of the last fit:
  // a move or a size of the reader ends it, a fit starts it again (12b,
  // "The fit"; D171).
  let automatic = false;

  function size() {
    return { cw: stage.clientWidth, ch: stage.clientHeight };
  }

  function apply() {
    const { cw, ch } = size();
    if (cw === 0 || ch === 0) return;
    top = stage.getBoundingClientRect().top;
    svg.setAttribute('viewBox', `${camera.x} ${camera.y} ${cw / camera.k} ${ch / camera.k}`);
    percent.textContent = `${Math.round(camera.k * 100)}%`;
  }

  // The fit (12b): the level is centred in the free width, and a low
  // level is a little above the middle. With the small card, the free
  // width is the space at the left of the card, for each level. `after`
  // is the move that shows the selected box, which belongs to the fit.
  function fit(after) {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    // The line of facts lies over the bottom of the stage.
    const facts = stage.querySelector('.facts');
    const ah = ch - 26 - (facts ? facts.offsetHeight : 0) - 8;
    const c = room();
    const free = cw - c;
    const fitOf = (a) => Math.min(a / W, ah / H, LARGEST_FIT);
    const k = Math.max(fitOf(free - 16), 0.01);
    camera.k = k;
    camera.x = (W - free / k) / 2;
    camera.y = -26 / k - Math.max(0, ah / k - H) * 0.35;
    fitted = true;
    apply();
    if (after) after();
    automatic = true;
  }

  // The stage changed its size, and the window did not (12b): the note
  // shows or goes away. Before the first fit, this is the first layout,
  // so the picture fits. Else the scale stays, and the picture stays at
  // its place in the window: the stage only shows more or less of it.
  function follow() {
    if (!fitted) {
      fit();
      return;
    }
    const now = stage.getBoundingClientRect().top;
    camera.y += (now - top) / camera.k;
    apply();
  }

  // Multiplies k by the factor around a point of the stage in px.
  function scaleAt(factor, px, py) {
    // A fit can be under SMALLEST: then `−` keeps k.
    const k = Math.min(LARGEST, Math.max(Math.min(SMALLEST, camera.k), camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    automatic = false;
    apply();
  }

  function moveBy(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    automatic = false;
    apply();
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // In a frame the map is first not active: the wheel belongs to the page
  // around it. A press in the stage makes it active (the press keeps its
  // own effect); a press outside the stage, the loss of the focus of the
  // frame, or Escape as its last step make it not active (12b, "The map
  // in a frame"; D170). In the top window it is always active.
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

  // The wheel: with Ctrl or Cmd (and a pinch), the size around the
  // pointer; without a key, the move. Not active: nothing, not prevented.
  stage.addEventListener('wheel', (event) => {
    if (!active) return;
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
    // The map in a frame takes the wheel; `release` ends it (Escape).
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAtCentre,
    moveBy,
    // The size of the picture of the level: the width and the height of
    // its places.
    setPicture(width, height) {
      camera.width = width;
      camera.height = height;
    },
  };
}

// A box that must show (12b, "Showing a box"): when it is not completely
// in the free area of the stage, the picture moves by the smallest amount
// that shows it, with 16 px of space. The free area is the stage less the
// room of the small card at the right (`room`, 0 with no small card) and
// the line of facts at the bottom.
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
  if (dx !== 0 || dy !== 0) camera.moveBy(dx, dy);
}

// The move with the main button on the empty stage (12b). A press and a
// release less than 3 px apart is a click: `onClick` gets it. In a frame
// a touch never moves the picture: the browser scrolls the page around
// it, and a tap is still a click (12b, "The map in a frame"; D170).
function followDrag(svg, camera, onClick) {
  const framed = inFrame();
  let press = null;
  svg.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest('.box')) return;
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
// What lies over the picture (12a): the title of level 1 and the line of
// facts with the button `Legend`.

// The title of level 1; inside an open part there is no title.
function showTitle(node, data, level) {
  node.replaceChildren();
  node.hidden = level.data.open !== null;
  if (node.hidden) return;
  const count = level.data.facts.parts;
  append(node, [
    element('span', 'repository', data.repository),
    element('span', 'level', `level 1 · ${plural(count, 'part', 'parts')}`),
  ]);
}

// The line of facts: the counts of now of the level, and what the map did
// not look for (D46, D52).
function showFacts(node, data, level, parts, button) {
  const facts = level.data.facts;
  const items = [
    plural(facts.parts, 'part', 'parts'),
    plural(facts.relations, 'relation', 'relations'),
  ];
  if (facts.outside > 0) {
    items.push(plural(facts.outside, 'related part outside', 'related parts outside'));
  }
  let earth = null;
  if (facts.noDescription > 0) {
    const code = level.data.parts.filter((name) => {
      const part = parts.get(name);
      return part && !isDataStore(part);
    }).length;
    earth = code === 1
      ? '1 of 1 part has no description in the code'
      : `${facts.noDescription} of ${code} parts have no description in the code`;
  }
  const texts = [];
  for (const item of data.now.notLookedFor) {
    if (!texts.includes(item.text)) texts.push(item.text);
  }
  const notLooked = texts.length > 0 ? `The map did not look for ${texts.join(', ')}` : null;
  const all = [...items, earth, notLooked].filter((item) => item !== null);
  const text = element('span', 'facts-text');
  all.forEach((item, index) => {
    if (index > 0) append(text, ' · ');
    append(text, item === earth ? element('span', 'earth', item) : item);
  });
  text.title = all.join(' · ');
  node.replaceChildren(text, button);
  node.hidden = false;
}
// The note under the bar (12a, "The note"): the line of a snapshot in
// the modes `file` and `shared`, the summary of the change view with the words of the
// compared point, and the help of the impact view. It is hidden when it
// has no item.

// A date and time of a snapshot in UTC, to the minute.
function utcMinute(text) {
  return `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;
}

// The line of a snapshot (14e, D89): in a shared page with the stop date
// of the answer of the service.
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

// The summary of the change view (12c, D99): four counts of the level,
// then the words of the compared point. With no change data, only the
// words that say why.
function changeSummary(data, levelChange) {
  const words = element('span', 'compared', comparedWords(data.compared, data.uncommitted));
  const title = comparedTitle(data.compared);
  if (title) words.title = title;
  if (!levelChange) return element('span', 'summary-line', words);
  const counts = element('span', 'tallies', SUMMARY.map(([key, cls, sign, word]) => {
    const n = levelChange.counts[key];
    return element('span', n === 0 ? `tally ${cls} zero` : `tally ${cls}`, `${sign}${n} ${word}`);
  }));
  counts.title = 'The parts at this level, by mark';
  return element('span', 'summary-line', [counts, words]);
}

// Draws the note for the view, the level and the selected part, with the
// notices of a position that the page changed (12f).
function showNote(node, data, change, state, notices) {
  node.replaceChildren();
  if (data.mode === 'file' || data.mode === 'shared') append(node, snapshotLine(data));
  if (state.view === 'change') {
    append(node, changeSummary(data, change ? change.level(state.open) : null));
  }
  if (state.view === 'impact' && state.sel === null) {
    append(node, element('span', 'help', 'Select a part to see what it uses and what uses it.'));
  }
  for (const text of notices) append(node, element('span', 'notice', text));
  node.hidden = node.childNodes.length === 0;
}
// The legend panel (12c, "The legend panel", "The legend of each view"):
// the marks of the view, the parts of the map with no description, and
// what the map did not look for.

// The entries of each view: the sample (its classes and its text) and
// the words. Words between backticks are in the code style.
const FRAME_ENTRIES = [
  ['frame', 'The open part: a frame around its parts, with its box at the top-left corner. Its related parts outside are outside the frame.'],
  ['box outside', 'A related part that is outside the open part.'],
];
const VIEW_ENTRIES = {
  structure: [
    ['line', 'An exact relation: "A uses B". The arrow is at the part that is used.'],
    ['line dashed', 'An approximate relation, from a parse of a `use` line or a path in Rust code.'],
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

// The sample of an entry: a box, a line (with its sign when it is new or
// removed), the frame, or the word "description not updated".
function sample(classes) {
  if (classes === 'stale') return element('span', 'sample stale-sample', NOT_UPDATED);
  const node = element('span', `sample ${classes}`);
  node.setAttribute('aria-hidden', 'true');
  if (classes === 'line m-new') append(node, element('span', 'sign-sample', '+'));
  if (classes === 'line m-removed') append(node, element('span', 'sign-sample', '−'));
  return node;
}

function heading(text) {
  return element('h2', 'legend-heading', text);
}

// `<n> of <m> parts have no description in the code`, for the whole map.
function noDescriptionLine(data) {
  const code = data.now.parts.filter((part) => !isDataStore(part));
  const n = code.filter((part) => !part.description).length;
  const text = code.length === 1
    ? `${n} of 1 part has no description in the code`
    : `${n} of ${code.length} parts have no description in the code`;
  return element('p', n === 0 ? 'legend-line' : 'legend-line earth', text);
}

// Each text of `notLookedFor` one time, in its order, with the places of
// that text under it as places of the code (12e).
function notLookedForList(data, links) {
  const texts = [];
  const places = new Map();
  for (const item of data.now.notLookedFor) {
    if (!places.has(item.text)) {
      texts.push(item.text);
      places.set(item.text, []);
    }
    if (item.place) places.get(item.text).push(item.place);
  }
  return element('ul', 'legend-list', texts.map((text) => element('li', null, [
    element('span', null, withCode(text)),
    places.get(text).map((place) => placeNode(links, place, false)),
  ])));
}

// Draws the panel for the view; `framed` is true when a part is open.
// Each place of the code is a link when the links give one (12e).
function showLegend(node, data, view, framed, links) {
  const entries = (framed ? FRAME_ENTRIES : []).concat(VIEW_ENTRIES[view]);
  node.replaceChildren(
    heading('Marks in this view'),
    element('ul', 'legend-entries', entries.map(([classes, words]) => element('li',
      classes === 'stale' ? 'stale-entry' : null,
      [sample(classes), element('span', 'words', withCode(words))]))),
    heading('This map'),
    noDescriptionLine(data),
  );
  if (data.now.notLookedFor.length > 0) {
    append(node, [heading('The map did not look for'), notLookedForList(data, links)]);
  }
}
// The view tabs of the bar (12a, "The bar"; 12f, "Accessibility") and the
// button `Legend` of the line of facts (12a, "The line of facts").

// Marks the chosen tab.
function showTabs(view) {
  for (const tab of document.querySelectorAll('#views [role="tab"]')) {
    tab.setAttribute('aria-selected', tab.dataset.view === view ? 'true' : 'false');
  }
}

// Each tab shows its view.
function startTabs(show) {
  for (const tab of document.querySelectorAll('#views [role="tab"]')) {
    tab.addEventListener('click', () => show(tab.dataset.view));
  }
}

// The button `Legend`: it shows or hides the panel; `draw` draws the
// panel when it shows.
function makeLegendButton(panel, draw) {
  const button = element('button', 'tool legend-button', 'Legend');
  button.type = 'button';
  button.setAttribute('aria-controls', panel.id);
  button.setAttribute('aria-expanded', 'false');
  button.addEventListener('click', () => {
    panel.hidden = !panel.hidden;
    button.setAttribute('aria-expanded', panel.hidden ? 'false' : 'true');
    draw();
  });
  return button;
}
// The path in the bar and the button `Parts` (12d), and the words of the
// live region after a new level (12f, "Accessibility").

const TREE_KEY = 'ikarita.tree';

// The path of the open part: `go(name)` opens a level (null: level 1),
// `keep()` removes the selection; `flash` when a new level came in.
function showPath(node, data, parts, open, actions, flash) {
  if (open === null) {
    node.replaceChildren(element('span', 'path-root', data.repository, { title: 'Level 1 of the repository' }));
    return;
  }
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) chain.unshift(part);
  const item = (content, title, action) => {
    const button = element('button', 'crumb', content, title ? { type: 'button', title } : { type: 'button' });
    button.addEventListener('click', (event) => action(event.detail === 0));
    return button;
  };
  node.replaceChildren(item(data.repository, 'Go to level 1', (keyboard) => actions.go(null, keyboard)));
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', kindWord(part)), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, 'Go to this level', (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      button.className = flash ? 'crumb current flash' : 'crumb current';
      button.setAttribute('aria-current', 'location');
    }
    append(node, [element('span', 'crumb-sign', '›', { 'aria-hidden': 'true' }), button]);
  }
}

// The button `Parts` hides or shows the aside; the browser keeps the
// choice when it can (D81).
function startPartsButton(button, main, aside, changed) {
  let shown = true;
  try {
    shown = localStorage.getItem(TREE_KEY) !== 'hidden';
  } catch (error) {
    // The tree shows.
  }
  const apply = () => {
    aside.hidden = !shown;
    main.classList.toggle('no-aside', !shown);
    button.setAttribute('aria-pressed', String(shown));
  };
  button.addEventListener('click', () => {
    shown = !shown;
    try {
      localStorage.setItem(TREE_KEY, shown ? 'shown' : 'hidden');
    } catch (error) {
      // The choice is not kept.
    }
    apply();
    changed();
  });
  apply();
}

function levelWords(data, parts, level, open) {
  const count = plural(level.data.facts.parts, 'part', 'parts');
  if (open === null) return `Level 1 of ${data.repository}, ${count}`;
  return `${kindWord(parts.get(open))} ${parts.get(open).label}, ${count} inside`;
}
// The rows of the tree (12d, "The rows"; D167): which row is under which,
// the folder rows, the name, the tooltip and the order of each row, and
// the rows that are open at the start. The rows follow the folders of the
// repository, from the paths that the map data already has. This file
// holds no DOM code.

// The key of a folder row: `dir:` and the path of the folder. No stable
// name starts with `dir:` (02d).
const FOLDER_KEY = 'dir:';

// The source folder of the root crate, and the folders of the packages of
// a root Go module, are open at the start when level 1 has at most this
// many code parts (12d, "Expanded rows").
const FEW_PARTS = 5;

// The names of the folders of a path of a file.
const folderOf = (file) => file.split('/').slice(0, -1);

// The folder of a code part of level 1, as a list of names (empty: the
// root folder). A Go module: the folder of its `go.mod`. A crate: the
// folder above the last `src` folder of its root file, else the folder of
// its root file (a root file at another path, 04a).
function partFolder(part) {
  const folder = folderOf(part.code.path);
  if (part.kind !== 'crate') return folder;
  const src = folder.lastIndexOf('src');
  return src === -1 ? folder : folder.slice(0, src);
}

// The order of the rows under one row: the rows with rows inside, then the
// rows with nothing inside, then the data stores; each group by name in
// byte order, then by key.
function rowOrder(a, b) {
  const group = (node) => (node.part && isDataStore(node.part) ? 2 : (node.children.length > 0 ? 0 : 1));
  return (group(a) - group(b)) || codeOrder(a.label, b.label) || codeOrder(a.key, b.key);
}

// The rows of the tree for these parts (the parts of one view). Gives
// { nodes, opened }: `nodes` by key, each { key, type ('repository',
// 'folder' or 'part'), part, source (the row of the source folder of the
// root crate), label, title, path, parent, children, carries (the row of
// the repository: the part of the root folder that has no row of its
// own) }; `opened`: the rows that are open at the start, in tree order.
function treeModel(repository, parts) {
  const nodes = new Map();
  const add = (key, fields) => {
    const node = { key, type: 'part', part: null, source: false, label: '', title: null, path: null, parent: null, children: [], carries: null, ...fields };
    nodes.set(key, node);
    return node;
  };
  const top = add('', { type: 'repository', label: repository, path: '' });
  const byName = new Map(parts.map((item) => [item.name, item]));
  const code = parts.filter((item) => item.parent === null && !isDataStore(item));
  const roots = code.filter((item) => partFolder(item).length === 0);
  // The part of the root folder is one row with the repository, when it
  // is the only one (D167).
  const root = roots.length === 1 ? roots[0] : null;
  const hasInside = (name) => parts.some((item) => item.parent === name);
  // The key of the row of each folder that a part owns.
  const owner = new Map([['', '']]);
  const own = (pathText, key) => { if (!owner.has(pathText)) owner.set(pathText, key); };
  // The parts whose row goes under the row of another part: resolved when
  // each row exists. A part with no row of its own gives its place to
  // the row of the repository.
  const under = [];
  // Each part that the walk up its folders places: its key, its folder,
  // and the depth and the row where the walk stops.
  const placed = [];

  if (root) {
    const file = folderOf(root.code.path);
    if (root.kind === 'crate' && file.length > 0 && hasInside(root.name)) {
      add(root.name, { part: root, source: true, parent: '', label: `${file[0]}/`, path: file[0], title: `crate ${root.label}: its code is in ${file[0]}/` });
      own(file[0], root.name);
    } else {
      top.carries = root.name;
    }
  }
  for (const item of code) {
    if (roots.length > 1 && roots.includes(item)) add(item.name, { part: item, parent: '' });
    if (roots.includes(item)) continue;
    const folder = partFolder(item);
    add(item.name, { part: item, path: folder.join('/') });
    own(folder.join('/'), item.name);
    placed.push([item.name, folder, 0, '']);
  }
  for (const item of parts) {
    if (item.parent === null) {
      if (isDataStore(item)) add(item.name, { part: item, parent: '' });
      continue;
    }
    const module = byName.get(item.parent);
    if (item.kind !== 'go-package' || !module || module.parent !== null || (roots.length > 1 && roots.includes(module))) {
      add(item.name, { part: item });
      under.push([item.name, item.parent]);
      continue;
    }
    const base = partFolder(module);
    const folder = folderOf(item.code.path);
    add(item.name, { part: item, path: folder.join('/') });
    if (folder.length === base.length) under.push([item.name, module.name]);
    else {
      own(folder.join('/'), item.name);
      placed.push([item.name, folder, base.length, module.name]);
    }
  }
  const rowOf = (name) => (nodes.has(name) ? name : '');
  for (const [key, parent] of under) nodes.get(key).parent = rowOf(parent);
  // The row above a folder: the row of the nearest folder above it that a
  // part owns, else a new folder row; at the depth where the walk stops,
  // the row of the stop.
  const above = (folder, stop, stopKey) => {
    const at = folder.length - 1;
    if (at <= stop) return stopKey;
    const pathText = folder.slice(0, at).join('/');
    if (owner.has(pathText)) return owner.get(pathText);
    const key = `${FOLDER_KEY}${pathText}`;
    if (!nodes.has(key)) {
      add(key, { type: 'folder', label: `${folder[at - 1]}/`, path: pathText, title: `folder ${pathText}/` });
      nodes.get(key).parent = above(folder.slice(0, at), stop, stopKey);
    }
    return key;
  };
  for (const [key, folder, stop, stopName] of placed) nodes.get(key).parent = above(folder, stop, rowOf(stopName));
  for (const node of nodes.values()) if (node.key !== '') nodes.get(node.parent).children.push(node.key);

  // A folder row whose only row inside is a folder row is one row with it.
  const compact = (key) => {
    const node = nodes.get(key);
    node.children = node.children.map((child) => {
      let folder = nodes.get(child);
      while (folder.type === 'folder' && folder.children.length === 1 && nodes.get(folder.children[0]).type === 'folder') {
        const inner = nodes.get(folder.children[0]);
        inner.label = `${folder.label}${inner.label}`;
        inner.parent = key;
        nodes.delete(folder.key);
        folder = inner;
      }
      return folder.key;
    });
    node.children.forEach(compact);
  };
  compact('');

  for (const node of nodes.values()) {
    if (node.type !== 'part' || node.source) continue;
    node.title = `${kindWord(node.part)} ${node.part.label}`;
    node.label = node.part.label;
    // The name of a Go module or a Go package does not repeat the folder
    // of the row above it (D167).
    const parentPath = nodes.get(node.parent).path;
    const go = node.part.kind === 'go-module' || node.part.kind === 'go-package';
    if (go && node.path !== null && parentPath !== null && node.path !== parentPath
      && (parentPath === '' || node.path.startsWith(`${parentPath}/`))) {
      node.label = parentPath === '' ? node.path : node.path.slice(parentPath.length + 1);
    }
  }
  for (const node of nodes.values()) node.children.sort((a, b) => rowOrder(nodes.get(a), nodes.get(b)));

  // Open at the start: each folder row that is not inside a part; the
  // folders inside the root Go module and the source folder of the root
  // crate only when level 1 has few code parts (12d).
  const few = code.length <= FEW_PARTS;
  const opened = [];
  const walk = (key, free) => {
    const node = nodes.get(key);
    const leads = (inner) => inner.part && inner.part.parent === null && !isDataStore(inner.part) && !inner.source;
    const holdsTop = (inner) => leads(inner) || inner.children.some((child) => holdsTop(nodes.get(child)));
    if (free && node.type === 'folder' && (few || holdsTop(node))) opened.push(key);
    if (node.source && few) opened.push(key);
    for (const child of node.children) walk(child, free && (node.type !== 'part' || node.key === ''));
  };
  walk('', true);
  return { nodes, opened };
}
// The tree of parts in the aside (12d): the drawing of the rows of
// `treeModel`, their looks, the expanded rows, the clicks, the keys, and
// the mark between the tree and the map.

// The icon of a kind, 14 × 11 px: the shapes of the boxes, small (12d).
function kindIcon(kind) {
  const paths = {
    crate: [roundedRectangle(14, 11, 3.2)],
    module: [roundedRectangle(14, 11, 0.6)],
    'go-module': ['M3 0H11L14 3V8L11 11H3L0 8V3Z'],
    'go-package': ['M0 0H10L14 4V11H0Z', 'M10 0V4H14'],
  }[kind] || ['M0 2.4A7 2.4 0 0 1 14 2.4V8.6A7 2.4 0 0 1 0 8.6Z', 'M0 2.4A7 2.4 0 0 0 14 2.4'];
  return svgElement('svg', { class: 'icon', width: 14, height: 11, 'aria-hidden': 'true' },
    paths.map((d, at) => svgElement('path', at ? { class: 'extra', d } : { d })));
}

// The icon of a folder row: the outline of a folder with a tab, not
// filled, so that it is not a part (12d, D167).
function folderIcon() {
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' },
    [svgElement('path', { d: 'M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z' }), svgElement('path', { d: 'M0.5 4H13.5' })]);
}

// The quiet mark of a closed folder row with a marked part inside (12c,
// "The marks in the tree"): `~` in the change view, `▲` and `▼` in the
// impact view; null when nothing inside has a mark.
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

// `world` gives the repository, the parts of now and the removed parts by
// name, and the actions: show (null: level 1), open, canOpen, light and
// markOf.
function makeTree(aside, world) {
  const tree = element('div', 'tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  aside.replaceChildren(element('div', 'aside-label', 'Parts'), tree);
  // The rows of the views: the removed parts have rows only in the change
  // view (12d).
  const now = [...world.parts.values()];
  const models = {
    plain: treeModel(world.repository, now),
    change: treeModel(world.repository, [...now, ...world.removed.values()]),
  };
  const expanded = new Set(['', ...models.plain.opened, ...models.change.opened]);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const model = () => (state.view === 'change' ? models.change : models.plain);
  const nodeOf = (key) => model().nodes.get(key);
  // The key of the row of a part: its own row, or the row of the
  // repository for the part of the root folder that has none.
  const keyOf = (name) => (nodeOf(name) ? name : (nodeOf('').carries === name ? '' : null));
  const rowOf = (key) => (key === null ? null : tree.querySelector(`[data-key="${CSS.escape(key)}"]`));
  const rows = () => [...tree.querySelectorAll('.row')];
  // The keys of the rows above a part, from the repository down.
  const above = (name) => {
    const keys = [];
    const start = nodeOf(keyOf(name));
    for (let node = start && start.parent !== null ? nodeOf(start.parent) : null; node; node = node.parent === null ? null : nodeOf(node.parent)) {
      keys.unshift(node.key);
    }
    return keys;
  };
  // The marks of the parts below a row.
  const marksBelow = (key) => nodeOf(key).children.flatMap((child) => {
    const mark = nodeOf(child).part ? world.markOf(child) : null;
    return [...(mark ? [mark] : []), ...marksBelow(child)];
  });
  const isOpen = (node) => node.key === state.open || (node.key === '' && (state.open === null || state.open === node.carries));
  const isFolder = (node) => node.type === 'folder' || node.source;

  function name(node) {
    if (!isFolder(node)) return element('span', 'name', node.label, { title: node.title });
    return element('span', 'name', [node.label.slice(0, -1), element('span', 'slash', '/')], { title: node.title });
  }

  function row(node, depth) {
    const key = node.key;
    const attributes = { 'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1 };
    const has = node.children.length > 0;
    if (has) attributes['aria-expanded'] = String(expanded.has(key));
    const item = element('div', ['row', isFolder(node) && 'folder', node.source && 'source'].filter(Boolean).join(' '), null, attributes);
    item.style.paddingLeft = `${8 + 13 * depth}px`;
    item.classList.toggle('open', isOpen(node));
    if (node.type === 'repository') {
      item.classList.add('repository');
      const mark = node.carries === null ? null : world.markOf(node.carries);
      append(item, [element('span', 'repo-icon', null, { 'aria-hidden': 'true' }), element('span', 'name', node.label),
        mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word })]);
      return item;
    }
    const chevron = element('span', `chev${has ? '' : ' none'}${expanded.has(key) ? ' turned' : ''}`, has ? '›' : null, { 'aria-hidden': 'true' });
    const closedFolder = node.type === 'folder' && !expanded.has(key) && state.view !== 'structure';
    const mark = node.part ? world.markOf(key) : (closedFolder ? folderMark(state.view, marksBelow(key)) : null);
    append(item, [chevron, isFolder(node) ? folderIcon() : kindIcon(node.part.kind), name(node),
      mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word })]);
    item.classList.toggle('removed', world.removed.has(key));
    item.classList.toggle('selected', key === state.sel);
    item.setAttribute('aria-selected', String(key === state.sel));
    if (key === state.open) item.setAttribute('aria-current', 'location');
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
    tree.replaceChildren(...items);
    focusKey = [focusKey, keyOf(state.sel), keyOf(state.open), ''].find((key) => key !== null && rowOf(key));
    rowOf(focusKey).tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  // A box under the pointer marks the row of its part, or with a dashed
  // line its nearest row that shows (D94).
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

  // A row shows in the aside: only the aside scrolls, never the page or a
  // page around a frame, as `scrollIntoView` would (D169).
  function reveal(item) {
    const area = aside.getBoundingClientRect();
    const box = item.getBoundingClientRect();
    if (box.top < area.top) aside.scrollTop -= Math.ceil(area.top - box.top);
    else if (box.bottom > area.bottom) aside.scrollTop += Math.ceil(box.bottom - area.bottom);
  }

  // A new position: the rows above the open and the selected part expand,
  // and the row of the selected part (else the open part, else the
  // repository) scrolls into the aside.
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
  // A click on a row: a folder opens or closes; a part shows; the
  // repository goes to level 1 (12d).
  const act = (key) => {
    focusKey = key;
    if (nodeOf(key).type === 'folder') toggle(key);
    else world.show(key === '' ? null : key);
  };
  const canOpen = (key) => Boolean(nodeOf(key).part) && world.canOpen(key);
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  // The second click of a double click: the first click drew the rows
  // again, so the browser sends no `dblclick`; `detail` counts the clicks.
  // It opens a part with parts inside, and does not close a folder again.
  tree.addEventListener('click', (event) => {
    const item = event.target.closest('.row');
    if (!item) return;
    const key = item.dataset.key;
    const chevron = event.target.closest('.chev:not(.none)');
    if (event.detail === 2 && !event.target.closest('.chev')) {
      if (canOpen(key)) world.open(key, false);
      if (canOpen(key) || nodeOf(key).type === 'folder') return;
    }
    if (event.detail > 1 && nodeOf(key).type === 'folder') return;
    if (chevron) toggle(key);
    else act(key);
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
      Enter: () => (canOpen(key) ? world.open(key, true) : act(key)),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
  });
  const pointer = (on) => (event) => {
    const item = event.target.closest('.row');
    if (item && item.dataset.key && nodeOf(item.dataset.key).part && !(event.relatedTarget && item.contains(event.relatedTarget))) {
      world.light(item.dataset.key, on);
    }
  };
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    tree.addEventListener(type, pointer(on));
  }
  return { show, markFromMap };
}
// The lists of the card (12e): the neighbours of a part, made from the
// lines of its level (14a, "The neighbours on the page"), "Uses", "Used
// by", and "Entry points and pages".

// A section: a heading, with a count in a chip, then its content.
function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : element('span', 'count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The neighbours of a part S (07b): the lines of now of the level whose
// open part is the parent of S, and the parts at a depth of 2 or more of
// the walk of the impact view.
function neighboursOf(part, levels, relations) {
  const level = levels.get(part.parent === null ? '' : part.parent);
  const lines = [];
  (level ? level.places.lines : []).forEach((place, at) => {
    if (!place.removed) lines.push({ from: place.from, to: place.to, line: level.data.lines[at] });
  });
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name)
    .map((item) => ({ part: item[other], line: item.line, direct: directOf(item.line, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const indirect = (forward) => [...walkFrom([part.name], lines, forward).values()].filter((depth) => depth > 1).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

// A link to a part: its kind word and its label.
function partLink(part, cls, go) {
  const link = element('button', `part-link ${cls}`, [element('span', 'link-kind', kindWord(part)), ' ', part.label], { type: 'button' });
  link.addEventListener('click', () => go(part.name));
  return link;
}

// "Uses" or "Used by": a sample of the line, the other part, how the
// relation was found (D48), and its places (D28).
function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return element('li', 'neighbour', [
      element('div', 'neighbour-head', [
        element('span', line.exact ? 'line-sample' : 'line-sample approximate', null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      element('div', 'how', withCode(`${how}: ${foundWords(line, direct)}`)),
      element('div', 'places', (direct ? direct.found : []).map((found) => placeNode(world.links, found.place, false))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? element('ul', 'neighbours', rows) : element('p', 'none-here', 'None at this level.'),
    indirect > 0 && element('p', 'indirect-count', `Indirect: ${plural(indirect, 'more part', 'more parts')}, through the parts above.`),
  ]);
}

// The parts inside a part, at each depth.
function insideParts(name, all) {
  return [...all.values()].filter((part) => {
    for (let up = part.parent; up !== null; up = all.has(up) ? all.get(up).parent : null) if (up === name) return true;
    return false;
  });
}

// The order of 02b: the entry points by interface type, label and place,
// then the pages by label and place.
function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : INTERFACE_BADGES.findIndex(([value]) => value === item.item.interface));
  const [p, q] = [a.item.place, b.item.place];
  return rank(a) - rank(b) || codeOrder(a.item.label, b.item.label) || codeOrder(p.path, q.path)
    || (p.line === null ? -1 : p.line) - (q.line === null ? -1 : q.line);
}

// "Entry points and pages" of the part and of each part inside it (D33,
// D111); in the change view with the new and removed items. Null with no
// item.
function entrySection(part, world) {
  const items = [];
  const owners = [part, ...insideParts(part.name, world.parts)];
  for (const owner of owners) {
    for (const item of owner.entryPoints) items.push({ item, owner, page: false, change: null });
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
  return section('entries', 'Entry points and pages', items.length, element('ul', 'entry-list',
    items.sort(itemOrder).map(({ item, owner, page, change }) => element('li', 'entry', [
      element('div', 'entry-head', [
        element('span', 'badge entry-badge', page ? 'Page' : badges.get(item.interface) || item.interface),
        element('span', 'entry-label', item.label),
        owner !== part && [' · ', partLink(owner, 'owner', world.go)],
        change && element('span', `item-chip m-${change}`, change),
      ]),
      element('div', 'entry-place', placeNode(world.links, item.place, change === 'removed')),
    ]))));
}
// The card of the selected part (12e): its head, its sections in order,
// the card of a removed part, and the large card (D43, D96, D102).

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';

function cardButton(text, primary, action) {
  const button = element('button', primary ? 'card-button primary' : 'card-button', text, { type: 'button' });
  button.addEventListener('click', (event) => action(event.detail === 0));
  return button;
}

// The head. `box` is the box of the part on the drawing: it has the words
// of the mark and says if the part is outside or open.
function cardHead(part, removed, box, world) {
  const head = element('div', 'card-head', [
    element('div', 'card-kind', [element('span', 'kind', kindWord(part)), outputWords(part).map((word) => element('span', 'chip', word))]),
    element('h2', removed ? 'card-label removed' : 'card-label', part.label),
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

// "Facts" of a data store, or "What it does" of a code part with the age
// of its description (12e, D52, D117, D147).
function aboutSection(part, removed, world) {
  if (isDataStore(part)) {
    return section('about', 'Facts', null, element('ul', 'facts-list',
      storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, element('code', null, value)]))));
  }
  const text = part.description;
  const content = [];
  if (!text) content.push(element('p', 'no-description', 'No description in the code. The description of a part is its doc comment.'));
  else if (part.kind !== 'crate') content.push(text.docComment ? docText(text.docComment.text) : null);
  else {
    for (const [from, block] of [['From Cargo.toml', text.cargoDescription], ['From the doc comment', text.docComment]]) {
      if (block) content.push(element('div', 'text-block', [element('div', 'text-from', from), docText(block.text)]));
    }
  }
  const age = text && !removed ? world.ages.get(part.name) : null;
  if (ageWords(age)) {
    const changed = world.view === 'change' && world.change && world.change.part(part.name);
    content.push(element('p', changed && changed.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age),
      age.commit ? { title: age.commit } : null));
  }
  if (removed) content.push(element('p', 'removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`));
  return section('about', 'What it does', null, content);
}

// The sections, in the order of the small card; the large card puts
// "Uses" and "Used by" in the second column.
function cardSections(part, removed, world) {
  const left = [aboutSection(part, removed, world)];
  if (part.tags.length > 0) {
    left.push(section('tags', 'Tags', null, element('div', 'tag-list', part.tags.map((tag) => element('span', 'tag', tag)))));
  }
  if (!removed) left.push(entrySection(part, world));
  left.push(section('code', 'Code', null, [
    element('div', null, placeNode(world.links, part.code, removed)),
    element('p', 'stable-name', ['Stable name: ', element('code', null, part.name)]),
  ]));
  // A removed part has no neighbours of now (12e).
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world.levels, world.relations);
  return element('div', 'card-columns', [element('div', 'column-a', left), element('div', 'column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

// The card over the stage. The large card makes `covered` inert;
// `onSize(large)` runs after the button of the size.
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
    // The card of a part, or no card (null); the next card is small.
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
    // The room of the small card (12b): the width of the stage at the
    // right of its left side, 390 px; 0 with no small card.
    room: () => (card.hidden || large() ? 0 : stage.clientWidth - card.offsetLeft),
  };
}
// The button `Share position` and its tip (12f, "Share position"; D168).
// The tip hides after 6 seconds: the one timer of the page.

function startCopy(button, tip, mode, position) {
  let timer = null;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { tip.hidden = true; }, 6000);
  };
  const code = (words) => element('code', 'tip-command', words);
  button.addEventListener('click', () => {
    const text = position();
    let copied = text === '' ? 'view=structure' : text;
    // The mode `local` copies the position, and the tip says how to send
    // a link: `share` with the position, or with none at home (12f).
    let done = [element('strong', null, 'Position copied.'), ' This is not a link: only this position is copied.'];
    let failed = [element('div', null, 'The browser did not copy the position. Copy it from here.'), code(copied)];
    let rest = [element('div', 'tip-line', 'To send a link, run:'), code(text === '' ? 'ikarita share' : `ikarita share '${text}'`)];
    // The modes `file` and `shared` copy the complete address (12f); in a
    // shared page it has the key (14e, "Share position").
    const link = mode === 'file' || mode === 'shared';
    if (link) {
      copied = fullAddress(text);
      const who = mode === 'shared'
        ? ' Each person who has this link can open the map.'
        : ' Each person who can open this page opens it at this position.';
      done = [element('strong', null, 'Link copied.'), who];
      failed = [element('div', null, 'The browser did not copy the link. Copy it from here.'), code(copied)];
      rest = [];
    }
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show([...done, ...rest]), () => show([...failed, ...rest]));
  });
}
// The shared page (14e, "What the browser does"): the view of the share
// service has no data block. It checks the features, reads the key after
// `#`, fetches the locked bytes of the identifier of its path, unlocks
// them and draws the snapshot in the mode `shared`; else it shows one of
// the messages of 14e.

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

// The route of the locked bytes of a share (14b).
const SHARES_ROUTE = '/api/v1/shares/';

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

// The start of a shared page.
async function startShared() {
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
// The page: the position (the view, the open part, the selected part),
// the actions that change it, and the start (12f). Each change goes
// through `go`, which draws the map, the tree, the path, the note and
// the card, fits or moves the picture, and writes the address.

// The switch of the ground (12g): `data-ground`, kept when the browser can.
function startGround() {
  const root = document.documentElement;
  const buttons = [...document.querySelectorAll('#ground button')];
  const show = () => buttons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.ground === root.dataset.ground)));
  for (const button of buttons) {
    button.addEventListener('click', () => {
      root.dataset.ground = button.dataset.ground;
      try {
        localStorage.setItem('ikarita.ground', button.dataset.ground);
      } catch (error) {
        // A private window: the choice is not kept.
      }
      show();
    });
  }
  show();
}

function startMap(data) {
  document.title = `ikarita — ${data.repository}`;
  const byId = (id) => document.getElementById(id);
  const parts = new Map(data.now.parts.map((part) => [part.name, part]));
  const change = readChange(data);
  const removed = new Map((change ? change.removedParts : []).map((part) => [part.name, part]));
  const drawn = new Map([...parts, ...removed]);
  const levels = new Map(data.levels.map((level) => [level.open === null ? '' : level.open, level]));
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'title', 'facts', 'size', 'legend'].map(byId), cardSized);
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null };
  let impact = null;
  let pendingFit = false;
  let hovered = null;

  const levelOf = (open) => levels.get(open === null ? '' : open);
  // The level of now of a removed part, and its highest removed ancestor,
  // whose box is there (12f).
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
    onLevel: (open, name, view) => Boolean(levelOf(open)) && (name === open
      || levelOf(open).places.boxes.some((place) => place.part === name && (view === 'change' || !place.changeOnly))),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, state.open !== null, links);
  }

  // The mark of a row of the tree (12c, "The marks in the tree").
  function treeMark(name) {
    const item = state.view === 'change' && change ? change.part(name) : null;
    const kind = item && item.change ? item.change : (state.view === 'change' && removed.has(name) ? 'removed' : null);
    if (CHANGE_MARKS[kind] && kind !== 'may-be-affected') {
      return { ...CHANGE_MARKS[kind], sign: CHANGE_MARKS[kind].word[0], light: false };
    }
    if (item && item.changedInside) return { cls: 'm-changed', word: CHANGED_INSIDE, sign: '~', light: true };
    const mark = state.view === 'impact' && impact ? impact.boxes.get(name) : null;
    return mark && { cls: mark.uses ? 'i-uses' : 'i-usedby', word: impactWord(mark), sign: mark.uses ? '▼' : '▲', light: !mark.direct };
  }

  const focusBox = (name) => boxesOf(svg, name).slice(0, 1).forEach((box) => box.focus());
  const select = (name) => go({ ...state, sel: name });
  function openLevel(name, keyboard) {
    if (!levelOf(name)) return;
    go({ ...state, open: name, sel: null });
    if (keyboard) focusBox(name);
  }
  // Shows a part: the level that it is on, with the part selected (12d).
  function showPart(name) {
    if (name === state.open) select(name);
    else if (removed.has(name)) go({ ...state, open: removedPlace(name).open, sel: removedPlace(name).box });
    else go({ ...state, open: parts.get(name).parent, sel: name });
  }
  const levelOne = () => go({ ...state, open: null, sel: null });

  const world = {
    get view() { return state.view; },
    parts, removed, levels, change, links, relations: data.now.relations, compared: data.compared,
    ages: new Map(data.ages.map((age) => [age.part, age])),
    // A related part in the card: its box in the view, else the part (12e).
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
  };
  const tree = makeTree(byId('aside'), {
    repository: data.repository, parts, removed, open: openLevel, markOf: treeMark,
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), state.view === 'change') > 0,
    light: (name, on) => {
      lightPart(svg, name, on);
      hovered = on ? name : null;
    },
  });
  const pathActions = { go: (name, keyboard) => (name === null ? levelOne() : openLevel(name, keyboard)), keep: () => select(null) };

  function drawMap(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement && document.activeElement.closest ? document.activeElement.closest('.box') : null;
    drawLevel(svg, { level, parts: drawn, levels, relations: data.now.relations, view: state.view, open: openLevel }, entering);
    // A part that the view does not show is not selected (12f).
    if (state.sel !== null && boxesOf(svg, state.sel).length === 0) state.sel = null;
    if (state.view === 'change') paintChange(svg, changeMarks(change, level, parts, levels), frameOf(level.places, true));
    showTitle(byId('title'), data, level);
    showFacts(byId('facts'), data, level, parts, legendButton);
    showLegendFor();
    const picture = pictureOf(level.places, state.view === 'change');
    camera.setPicture(picture.width, picture.height);
    if (focused) focusBox(focused.dataset.part);
    if (hovered !== null) lightPart(svg, hovered, true);
  }

  // The move that shows the selected box at the left of the small card
  // (12b, "Showing a box").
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

  // Each change of the position; `how` is { notices, replace (the same
  // entry of the history), first (the start) }.
  function go(next, how = {}) {
    const level = next.open !== state.open || how.first;
    const view = next.view !== state.view;
    const chosen = next.sel !== state.sel;
    Object.assign(state, next);
    if (level || view) drawMap(level && !how.first);
    showTabs(state.view);
    impact = state.view === 'impact' && state.sel !== null ? impactMarks(levelOf(state.open), state.sel) : null;
    if (state.view === 'impact') paintImpact(svg, impact);
    showSelection(svg, state.sel, state.view !== 'impact');
    showNote(note, data, change, state, how.notices || []);
    tree.show({ ...state });
    showPath(byId('path'), data, parts, state.open, pathActions, level && !how.first);
    card.show(state.sel === null ? null : drawn.get(state.sel), removed.has(state.sel), boxesOf(svg, state.sel)[0], world);
    if (level && !how.first) byId('live').textContent = levelWords(data, parts, levelOf(state.open), state.open);
    // A new view fits again while the picture is at its automatic fit
    // (12b, "The fit"; D171).
    if (level || (view && camera.isAutomatic())) fit();
    else if (chosen) showSelectedBox();
    writeAddress(canonical(state, data.homeOpen), !how.replace && (level || view));
  }

  // The start, Back and Forward, and a new text after `#`: the position of
  // the address, else `start` (12f, "Home and the start").
  function readAddress(first) {
    const text = addressText();
    // The second event of one move, after the page wrote the address.
    if (!first && text === canonical(state, data.homeOpen)) return;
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
      const before = state.open;
      const parent = parts.get(before) ? parts.get(before).parent : null;
      go({ ...state, open: levelOf(parent) && parent !== null ? parent : null, sel: null });
      focusBox(before);
    } else if (camera.isActive()) camera.release();
  }

  const toggle = (box) => select(state.sel === box.dataset.part ? null : box.dataset.part);
  svg.addEventListener('click', (event) => {
    const box = event.target.closest('.box');
    if (box) toggle(box);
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
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    svg.addEventListener(type, light(on));
  }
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
  // A new size of the window fits the picture again while it is at its
  // automatic fit; else, as a new size of the stage alone, it keeps the
  // scale and the place of the picture (12b, "The fit"; D171).
  window.addEventListener('resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  window.addEventListener('popstate', () => readAddress(false));
  window.addEventListener('hashchange', () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  startCopy(byId('share'), byId('tip'), data.mode, () => canonical(state, data.homeOpen));
  svg.hidden = false;
  byId('size').hidden = false;
  readAddress(true);
}

startGround();
// The view of the share service has no data block (16a): it is a shared
// page (14e).
if (document.getElementById('ikarita-data') === null) startShared();
else {
  const data = readData();
  if (data === null) showError('The data in this page cannot be read. Run "ikarita open" again.');
  else startMap(data);
}
})();
