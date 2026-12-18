/* ikarita 0.1.0-alpha.8 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
"use strict";
(function () {
// The DOM helpers (12a): a text of the data is a text node or an
// attribute value; the script never writes HTML.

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
// The words of the page (02a, 02b, 12b, 12e) for the machine values of
// the map data. The word of a part is in the map data (D204).

const OUTPUT_WORDS = {
  library: 'library',
  binary: 'binary',
  worker: 'Worker',
  'desktop-app': 'desktop app',
};

// The reasons of the files of an App that are not on the map (19b, D203):
// the word for one file and for more.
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

// A fact whose word is its name, as `queue` or `binding`, has no entry:
// the page shows the name (D317).
const FACT_WORDS = {
  'database-name': 'database name',
  'bucket-name': 'bucket name',
  'queue-name': 'queue name',
  'class-name': 'class name',
  'defined-in': 'defined in',
  'script-name': 'script name',
  worker: 'Worker',
  'wrangler-file': 'Wrangler file',
  schema: 'Prisma schema',
  variable: 'variable that these files read',
  'variable-by-name': 'variable with its name',
  schedule: 'schedule (UTC)',
  'vercel-file': 'vercel.json',
};

// What the code does not prove, for each role that is not code (21d,
// D283). The map data does not hold these texts.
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
};

// True for a code part: an app, or a part inside an app. The other roles
// (data, outside service, job) show facts in place of a description (02a).
function isCode(part) {
  return part.role === 'app' || part.role === 'inside';
}

// The outputs that the word of the part does not already say: a `Vite
// website` is a website, and a program is a binary (D242).
function outputWords(part) {
  const said = part.word.toLowerCase();
  return part.outputs.map((output) => OUTPUT_WORDS[output] || output)
    .filter((word) => !said.includes(word.toLowerCase()) && !(word === 'binary' && said.includes('program')));
}

// The badges of a code part: its interface types, then `Page` (D33,
// D111); none that line 1 already says (D242, D268).
function badgeWords(part) {
  const found = new Set(part.entryPoints.map((entry) => entry.interface));
  const said = new Set([part.word, ...outputWords(part)].join(' ').toLowerCase().split(/\s+/));
  const words = INTERFACE_BADGES.filter(([value, word]) => found.has(value) && !said.has(word.toLowerCase()))
    .map(([, word]) => word);
  if (part.pages.length > 0) words.push('Page');
  return words;
}

// The facts of a part that is not code, each as a word and a value.
function storeFacts(part) {
  return part.facts.map((fact) => [FACT_WORDS[fact.name] || fact.name, fact.value]);
}

// How a line was found (12e): each word of `found` of `direct` (the
// relation of the line, 14a, or null) once, then the parts inside.
function foundWords(line, direct) {
  const words = [];
  for (const item of direct ? direct.found : []) {
    // A binding, a served folder, a package, a queue, a handler, an
    // address and a path name their item (19d: "serves `web/dist`"; 21d:
    // "runs `scheduled`"; 22d: "address `api.nasa.gov`").
    const named = { binding: 'binding', 'served-folder': 'serves', 'served-folder-above': 'serves', package: 'package', consumes: 'takes messages from', runs: 'runs', address: 'address', calls: 'calls' }[item.fact];
    const word = named
      ? (item.name === null ? named : `${named} \`${item.name}\``)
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
  // A folder changes only inside (20a).
  if (box.mark === 'changed' && (part ? part.change !== 'changed' : name.startsWith('dir:'))) mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part && part.descriptionNotUpdated) mark.stale = true;
  return mark;
}

// The level on which the open part is a box: of its parent, else up to
// level 1 (12c).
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

// The marks of the impact view on one level (07d): { seeds, boxes, lines,
// usedBy, uses }, or null; a mark is { uses, direct } (12c).
function impactMarks(level, selected) {
  const places = level.places;
  const now = places.boxes.filter((place) => !place.changeOnly);
  let seeds;
  if (selected !== null && selected === level.data.open) {
    seeds = now.filter((place) => !place.band.endsWith('level'))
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
const SNAPSHOT_VERSION = 6;
const MAP_FORMAT = 4;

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

// The page of an error (12a): the message fills the stage.
function showError(message) {
  document.getElementById('main').classList.remove('no-aside');
  document.getElementById('aside').hidden = false;
  document.getElementById('note').hidden = true;
  // The attribute, not the property: an SVG element has no `hidden`.
  for (const id of ['map', 'facts', 'size', 'parts', 'path', 'views', 'share']) {
    document.getElementById(id).setAttribute('hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  box.setAttribute('role', 'alert');
  document.getElementById('stage').appendChild(box);
}
// The unlock of a shared snapshot (14d, steps 1 to 4). Each failure is
// `wrong-key` (14e): a wrong key and damaged data look the same.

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

// The output of a (de)compression stream (14d); `wrong-key` over
// `largest` bytes.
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

// The word of a part, with the sign of its role before it when it has one.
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

// A place `<path>:<line>` or `<path>`, a link only to that exact place;
// `before` has no test of `notCommitted` (D146).
function placeNode(links, place, before) {
  const text = place.line === null ? place.path : `${place.path}:${place.line}`;
  const base = before ? links.before : links.now;
  if (base === null || (!before && links.notCommitted.has(place.path))) return element('span', 'place', text);
  const path = place.path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/');
  const href = `${base}${path}${place.line === null ? '' : `#L${place.line}`}`;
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

// The steps of "From a position to what the page shows" (12f). Gives
// the position and the notices.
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

// The item `k=<key>` of a shared page (12f, "The address and the
// history"): always first after `#`; '' in the other modes.
let addressKey = '';

function keepAddressKey(keyText) {
  addressKey = `k=${keyText}`;
}

// The text after the first `#`, or null with no `#`; without `k=<key>`
// in a shared page.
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

// True when the page is in a frame (12b); the `try` keeps it safe.
function inFrame() {
  try {
    return window.self !== window.top;
  } catch (error) {
    return true;
  }
}

// Writes the canonical text in the history (12f). In a frame home has no
// `#`: an empty fragment scrolls the page around the frame (D169).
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
// The box of a part (12b): its group, shape, text and title.

// A word of a mark (12c), hidden with no mark: first on line 1, or under
// the description ("description not updated").
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// The text of a box: the kind word and chips, the label, the description
// or the facts, and the badges.
function levelText(part, ending) {
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', 'label', part.label),
  ];
  if (!isCode(part)) {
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

// The room of the kind word of an outside box in px, beside the chip
// `outside`: a word of n characters is n × 6.2 px wide (monospace).
const OUTSIDE_ROOM = { outside: 60, job: 67 };

// The text of an outside box: the kind word with the chip `outside`, and
// the label.
function outsideText(part) {
  const kind = kindNodes(part);
  if (part.word.length * 6.2 > (OUTSIDE_ROOM[part.role] || 91)) kind.at(-1).classList.add('long');
  return [
    element('div', 'l1', [
      markWord('mark-word'),
      kind,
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
  // Not a stop of Tab: the box is the stop (12f).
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
// { outside, insideCount, open }.
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  const label = partName(part);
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
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  const ending = look.insideCount > 0 ? insideButton(look.insideCount, look.open) : null;
  group.appendChild(placedText(place, '', look.outside ? outsideText(part) : levelText(part, ending)));
  group.appendChild(svgElement('title', {}, partName(part)));
  return group;
}
// The folder box and the section `Inside` of its card (20b, D255). The
// page gives a folder the role `folder`; it has no description (D52).

// The inside counts of a folder with a mark in the change view (20a): each
// count that is not 0, with its sign and its colour.
function insideCounts(counts) {
  return SUMMARY.slice(0, 3).filter(([key]) => counts[key] > 0)
    .map(([key, cls, sign, word]) => [element('span', cls, `${sign}${counts[key]} ${word}`), ' · ']);
}

// One folder box. `look` is { insideCount, open, items (the labels of its
// items), counts (the inside counts, or null) }.
function folderGroup(place, part, look) {
  const { width: w } = place;
  const label = `folder ${part.label}, ${look.insideCount} inside`;
  return svgElement('g', {
    class: 'box folder',
    transform: `translate(${place.x} ${place.y})`,
    role: 'button',
    tabindex: 0,
    'aria-pressed': 'false',
    'aria-label': label,
    'data-label': label,
    'data-part': part.name,
  }, [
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

// `Inside` of the card of a folder: each item as a link, by label, and the
// number of relations between the parts inside.
function insideSection(part, world) {
  const items = part.folder.items.map((name) => world.parts.get(name)).sort((a, b) => codeOrder(a.label, b.label));
  const count = part.folder.relations;
  return section('inside-items', 'Inside', items.length, [
    element('ul', 'inside-list', items.map((item) => element('li', null, partLink(item, 'inside-part', world.show)))),
    count > 0 && element('p', 'inside-relations', `${plural(count, 'relation', 'relations')} between the parts inside.`),
  ]);
}
// The drawing of one level (12b) from the places of the tool: the page
// calculates no place and no route (D91).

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

// The number for `<n> inside ›`: the parts of now of its level, or the
// inside boxes that the change view shows (12b).
function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all) return inner.data.facts.parts;
  return inner.places.boxes.filter((place) => !place.band.endsWith('level')).length;
}

// The folder that is the only content of a part, or null (D243): a click
// that opens the part goes through it.
function onlyFolder(name, levels, parts, all) {
  const inner = levels.get(name);
  const inside = inner ? inner.places.boxes.filter((place) => !place.band.endsWith('level') && (all || !place.changeOnly)) : [];
  const part = inside.length === 1 ? parts.get(inside[0].part) : null;
  return part && part.word === 'folder' && levels.has(part.name) ? part.name : null;
}

// The frame that a view draws, in the coordinates of the picture: its
// height is `frame.height` in the change view, else `frame.heightNow`.
function frameOf(places, all) {
  const frame = places.frame;
  if (!frame) return null;
  return { x: frame.x, y: frame.y, width: frame.width, height: all ? frame.height : frame.heightNow };
}

// Outside the change view, the places of now with their changes (D271).
function placesOf({ places }, all) {
  const now = !all && places.now;
  return now ? {
    ...places, ...now,
    boxes: places.boxes.filter((b) => !b.changeOnly).map((b) => ({ ...b, y: now.y[b.part] ?? b.y })),
    lines: places.lines.map((line, at) => ({ ...line, ...now.lines[at] })),
  } : places;
}

// The size that a view fits (D171): only the change view takes the room
// of its removed boxes.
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

// A text in a foreignObject of a place of the picture.
function placedText(place, cls, content) {
  const text = element('div', `text ${cls}`, content);
  text.style.width = `${place.width}px`;
  text.style.height = `${place.height}px`;
  return svgElement('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }, text);
}

// The height of a path box (20b).
const PATH_HEIGHT = 34;

// The text of a path box: the repository, the label of a folder with its
// `/`, or the label of a part (20b, D267).
function pathLabel(item, parts, repository) {
  return item.name === null ? repository : parts.get(item.name).label;
}

// The frame, its head and the path boxes with the line "contains" (20b);
// a path box goes to its picture (D94).
function pathGroup(places, all, open, go, texts) {
  const frame = frameOf(places, all);
  const head = places.head;
  const at = head.text.lastIndexOf(' · ');
  const nodes = [
    svgElement('rect', { class: 'frame', ...frame }),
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
    const attributes = { class: 'path-box', transform: `translate(${item.x} ${item.y})` };
    if (last && open !== null) {
      Object.assign(attributes, { class: 'box open-part path-box', role: 'button', tabindex: 0, 'aria-pressed': 'false', 'aria-label': text, 'data-label': text, 'data-part': open });
    } else if (!last) {
      Object.assign(attributes, { class: 'path-box crumb', 'aria-hidden': 'true' });
    }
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

// Draws the level in the SVG. Only the change view shows a box with
// `changeOnly` and a line with `removed` (12b).
function drawLevel(svg, view, entering) {
  const { level, parts, levels, relations } = view;
  const { data } = level;
  const all = view.view === 'change';
  const places = placesOf(level, all);
  // The line of the data at the same position as the line of the places
  // (14a): the two lists have the same length and order.
  const lines = svgElement('g', { class: 'lines' });
  places.lines.forEach((place, at) => {
    if (place.removed && !all) return;
    lines.appendChild(lineGroup(place, data.lines[at], parts, relations));
  });
  const shown = places.boxes.filter((place) => all || !place.changeOnly);
  shown.sort((a, b) => a.y - b.y || a.x - b.x);
  const boxes = svgElement('g', { class: 'boxes' });
  for (const place of shown) {
    const part = parts.get(place.part);
    if (!part) continue;
    const look = {
      outside: place.band.endsWith('level'),
      insideCount: insideOf(levels.get(place.part), all),
      open: () => view.open(place.part),
    };
    const group = part.folder ? folderGroup(place, part, {
      ...look,
      items: part.folder.items.map((name) => parts.get(name).label).join(', '),
      counts: all && view.counts.get(part.name),
    }) : boxGroup(place, part, look);
    boxes.appendChild(group);
  }
  const path = pathGroup(places, all, data.open, view.go, view.texts);
  if (entering) {
    lines.classList.add('entering');
    boxes.classList.add('entering');
  }
  svg.setAttribute('class', `map view-${view.view}`);
  svg.replaceChildren(path, lines, boxes);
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
// The marks on the drawing (12c): classes on a box or a line, the word
// of a box, the sign of a new or removed line. The style has the colours.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'seed', 'stale'];

// Removes each mark of the drawing.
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

// One mark on a box: its classes, its word, and the word in its label.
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

// The point of the sign of a line: the first of 0.5, 0.4, 0.6, 0.3, 0.7
// of its length not within 12 points of the frame top or bottom (12c).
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
// The motion between two views (12b, "The motion"; issue #6, D292): the
// boxes, the frame, the lines and the viewBox go from their places in the
// last view to the places of the new view in 0.2 s, ease-out. The tool
// calculated both places (D91). A route that changes goes through the
// forms between its old and its new points, so a line never leaves its
// boxes. A box or a line that only the new view has comes in during the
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

// The points along the route `d`, measured on the path of the line.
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

// The steps of the motion: each sets its attributes at the time p (0 to
// 1) and the eased time e; at p = 1 each element is as the view drew it.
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
    });
  }
  return steps;
}

// The motion from the drawing `before` to the drawing of now.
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

// `room` gives the room of the small card at the right of the stage, or
// 0 with no small card.
function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0 };
  // The top of the stage in the window at the last view, and whether a
  // fit was ever applied (the first layout).
  let top = stage.getBoundingClientRect().top;
  let fitted = false;
  // True while the picture is at the last fit: a move or a size of the
  // reader ends it, a fit starts it (D171, D191).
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
    percent.textContent = `${Math.round(camera.k * 100)}%`;
    // The head of the frame stays at the left side of the stage (D331).
    const head = svg.querySelector('.frame-head');
    if (head) {
      const [x, y, end] = head.dataset.at.split(' ');
      head.setAttribute('transform', `translate(${Math.max(x, Math.min(camera.x + 8 / camera.k, end))} ${y})`);
    }
  }

  // The fit (12b): k of the full width, a low level a little above the
  // middle. `after` shows the selected box.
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

  // The stage changed its size, not the window (the note, 12b): the first
  // layout fits; later the scale and the place in the window stay.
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

  // A move of the page itself (12b, "Showing a box"): it keeps whether
  // the picture is automatic (D191).
  function shift(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  // A move of the reader: the picture is no longer automatic.
  function moveBy(dx, dy) {
    automatic = false;
    shift(dx, dy);
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // In a frame the map is first not active: the wheel belongs to the page
  // around it. A press in the stage makes it active; a press outside, the
  // loss of the focus or Escape ends it (D170). The top window: active.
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
  // pointer; without a key, the move. Not active, or over the card or the
  // legend: nothing, not prevented, so the card scrolls (D332).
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
    // True while the picture is automatic and the card changed the free
    // width since the fit (12b, D326).
    roomChanged: () => automatic && fitRoom !== room(),
    // The map in a frame takes the wheel; `release` ends it (Escape).
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAtCentre,
    moveBy,
    shift,
    // The size of the picture of the level: the width and the height of
    // its places.
    setPicture(width, height) {
      camera.width = width;
      camera.height = height;
      apply();
    },
  };
}

// A box that must show (12b): the smallest move that shows it with 16 px
// of space in the free area (the stage less `room` and the line of facts).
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
function showFacts(node, level, button, notRead) {
  const facts = level.data.facts;
  const items = [
    plural(facts.parts, 'part', 'parts'),
    plural(facts.relations, 'relation', 'relations'),
  ];
  if (facts.outside > 0) {
    items.push(plural(facts.outside, 'related part outside', 'related parts outside'));
  }
  let earth = null;
  // The same count as the head and as `N parts`: each box of the frame,
  // a folder and a data store too (D269).
  if (facts.noDescription > 0) {
    earth = `${facts.noDescription} of ${plural(facts.parts, 'part', 'parts')} ${facts.noDescription === 1 ? 'has' : 'have'} no description in the code`;
  }
  // The languages that no reader reads, on the first picture (D209).
  if (level.data.open === null && notRead.length > 0) {
    items.push(`not read: ${notRead.map((item) => `${item.language} ${plural(item.files, 'file', 'files')}`).join(', ')}`);
  }
  const all = [...items, earth].filter((item) => item !== null);
  const text = element('span', 'facts-text');
  all.forEach((item, index) => {
    if (index > 0) append(text, ' · ');
    append(text, item === earth ? element('span', 'earth', item) : item);
  });
  text.title = all.join(' · ');
  node.replaceChildren(text, button);
  node.hidden = false;
}
// The note under the bar (12a): the snapshot line, the summary of the
// change view, and the impact help. Hidden with no item.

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

// The summary of the change view (12c, D99): four counts, then the words
// of the compared point.
function changeSummary(data, levelChange) {
  const words = element('span', 'compared', comparedWords(data.compared, data.uncommitted));
  const title = comparedTitle(data.compared);
  if (title) words.title = title;
  if (!levelChange) return element('span', 'summary-line', words);
  const counts = element('span', 'tallies', SUMMARY.map(([key, cls, sign, word]) => {
    const n = levelChange.counts[key];
    return element('span', n === 0 ? `tally ${cls} zero` : `tally ${cls}`, `${sign}${n} ${word}`);
  }));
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

// Draws the note, with the notices of a changed position (12f).
function showNote(node, data, change, state, notices, impact, label) {
  node.replaceChildren();
  if (data.mode === 'file' || data.mode === 'shared') append(node, snapshotLine(data));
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

// The entries of each view: the sample (its classes and its text) and
// the words. Words between backticks are in the code style.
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

// The sample of an entry: a box, a line (with its sign when it is new or
// removed), the frame, or a word on a box.
function sample(classes) {
  if (classes === 'stale') return element('span', 'sample word-sample', NOT_UPDATED);
  if (classes === 'none') return element('span', 'sample word-sample none', 'no description in the code');
  if (classes.startsWith('role ')) return roleSign(classes.slice(5), null);
  const node = element('span', `sample ${classes}`);
  node.setAttribute('aria-hidden', 'true');
  if (classes === 'line m-new') append(node, element('span', 'sign-sample', '+'));
  if (classes === 'line m-removed') append(node, element('span', 'sign-sample', '−'));
  return node;
}

// The words of a part with no description, when the map has one (D184).
function noDescriptionEntry(data) {
  const code = data.now.parts.filter((part) => isCode(part));
  const n = code.filter((part) => !part.description).length;
  if (n === 0) return [];
  const many = code.length === 1 ? 'part' : 'parts';
  return [['none', `The part has no doc comment. This map has ${n} of ${code.length} ${many} with no description.`]];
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

// Draws the panel for the view and the picture (20b).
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
  );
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
    node.replaceChildren(element('span', 'path-root', data.repository, { title: 'The top of the repository' }));
    return;
  }
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) chain.unshift(part);
  const item = (content, title, action) => {
    const button = element('button', 'crumb', content, title ? { type: 'button', title } : { type: 'button' });
    button.addEventListener('click', (event) => action(event.detail === 0));
    return button;
  };
  node.replaceChildren(item(data.repository, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard)));
  for (const part of chain) {
    const content = [element('span', 'crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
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
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}
// The rows of the tree (12d; D167): they follow the folders of the
// repository, from the paths of the map data. No DOM code.

// The key of a folder row: `dir:` and the path of the folder. No stable
// name starts with `dir:` (02d).
const FOLDER_KEY = 'dir:';

// The folders of a root app are open at the start up to this many code
// parts on level 1 (12d).
const FEW_PARTS = 5;

// The names of the folders of a path of a file.
const folderOf = (file) => file.split('/').slice(0, -1);

// True when the stable name of a part is the folder of its code, as a Go
// module, not a crate (02d).
function isFolderPart(part) {
  const key = part.name.slice(part.name.indexOf(':') + 1);
  return key === (folderOf(part.code.path).join('/') || '.');
}

// The folder of an app as names (empty: the root): of its stable name,
// else above the last `src` of its code, else of its code (04a).
function partFolder(part) {
  const folder = folderOf(part.code.path);
  if (isFolderPart(part)) return folder;
  const src = folder.lastIndexOf('src');
  return src === -1 ? folder : folder.slice(0, src);
}

// The order of the rows under one row: rows with rows inside, rows with
// nothing inside, then parts that are not code; each by name, then key.
function rowOrder(a, b) {
  const group = (node) => (node.part && !isCode(node.part) ? 2 : (node.children.length > 0 ? 0 : 1));
  return (group(a) - group(b)) || codeOrder(a.label, b.label) || codeOrder(a.key, b.key);
}

// The rows of the tree for the parts of one view: { nodes, opened }.
// `carries`: the part of the root folder on the row of the repository.
function treeModel(repository, parts) {
  const nodes = new Map();
  const add = (key, fields) => {
    const node = { key, type: 'part', part: null, source: false, label: '', title: null, path: null, parent: null, children: [], carries: null, ...fields };
    nodes.set(key, node);
    return node;
  };
  const top = add('', { type: 'repository', label: repository, path: '' });
  const byName = new Map(parts.map((item) => [item.name, item]));
  const code = parts.filter((item) => item.parent === null && isCode(item));
  const roots = code.filter((item) => partFolder(item).length === 0);
  // The part of the root folder is one row with the repository, when it
  // is the only one (D167).
  const root = roots.length === 1 ? roots[0] : null;
  const hasInside = (name) => parts.some((item) => item.parent === name);
  // The key of the row of each folder that a part owns.
  const owner = new Map([['', '']]);
  const own = (pathText, key) => { if (!owner.has(pathText)) owner.set(pathText, key); };
  // The parts whose row goes under the row of another part, resolved
  // when each row exists.
  const under = [];
  // Each part that the walk up its folders places: its key, its folder,
  // and the depth and the row where the walk stops.
  const placed = [];

  if (root) {
    const file = folderOf(root.code.path);
    if (file.length > 0 && hasInside(root.name)) {
      add(root.name, { part: root, source: true, parent: '', label: `${file[0]}/`, path: file[0], title: `${root.word} ${root.label}: its code is in ${file[0]}/` });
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
      if (!isCode(item)) add(item.name, { part: item, parent: '' });
      continue;
    }
    const app = byName.get(item.parent);
    if (!isFolderPart(item) || !app || app.parent !== null || (roots.length > 1 && roots.includes(app))) {
      add(item.name, { part: item });
      under.push([item.name, item.parent]);
      continue;
    }
    const base = partFolder(app);
    const folder = folderOf(item.code.path);
    add(item.name, { part: item, path: folder.join('/') });
    if (folder.length === base.length) under.push([item.name, app.name]);
    else {
      own(folder.join('/'), item.name);
      placed.push([item.name, folder, base.length, app.name]);
    }
  }
  const rowOf = (name) => (nodes.has(name) ? name : '');
  for (const [key, parent] of under) nodes.get(key).parent = rowOf(parent);
  // The row above a folder: the nearest owned folder above it, else a new
  // folder row; the row of the stop at its depth.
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
    node.title = partName(node.part);
    node.label = node.part.label;
    // The name of a part that is a folder does not repeat the folder of the
    // row above it (D167).
    const parentPath = nodes.get(node.parent).path;
    if (isCode(node.part) && isFolderPart(node.part) && node.path !== null && parentPath !== null && node.path !== parentPath
      && (parentPath === '' || node.path.startsWith(`${parentPath}/`))) {
      node.label = parentPath === '' ? node.path : node.path.slice(parentPath.length + 1);
    }
  }
  for (const node of nodes.values()) node.children.sort((a, b) => rowOrder(nodes.get(a), nodes.get(b)));

  // Open at the start: each folder row not inside a part, and the root app
  // folders with few code parts (12d).
  const few = code.length <= FEW_PARTS;
  const opened = [];
  const walk = (key, free) => {
    const node = nodes.get(key);
    const leads = (inner) => inner.part && inner.part.parent === null && isCode(inner.part) && !inner.source;
    const holdsTop = (inner) => leads(inner) || inner.children.some((child) => holdsTop(nodes.get(child)));
    if (free && node.type === 'folder' && (few || holdsTop(node))) opened.push(key);
    if (node.source && few) opened.push(key);
    for (const child of node.children) walk(child, free && (node.type !== 'part' || node.key === ''));
  };
  walk('', true);
  return { nodes, opened };
}
// The tree of parts in the aside (12d): its rows, clicks and keys.

// The icon of a folder row: the outline of a folder with a tab, not
// filled, so that it is not a part (12d, D167).
function folderIcon() {
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' },
    [svgElement('path', { d: 'M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z' }), svgElement('path', { d: 'M0.5 4H13.5' })]);
}

// The quiet mark of a closed folder row with a marked part inside (12c),
// or null.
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
    append(item, [chevron, isFolder(node) ? folderIcon() : partIcon(node.part), name(node),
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

  // A new position: the rows above the open and selected part expand, and
  // the row of the selected part scrolls into the aside.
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
  // A click on a row (12d); a folder box acts as a part (20b).
  const isPart = (key) => Boolean(nodeOf(key).part) || world.isBox(key);
  const act = (key) => {
    focusKey = key;
    if (nodeOf(key).type === 'folder' && !world.isBox(key)) toggle(key);
    else world.show(key === '' ? null : key);
  };
  const canOpen = (key) => isPart(key) && world.canOpen(key);
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  // A double click (the first click drew the rows again, so no
  // `dblclick`): it opens a part with parts inside.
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
    if (item && item.dataset.key && isPart(item.dataset.key) && !(event.relatedTarget && item.contains(event.relatedTarget))) {
      world.light(item.dataset.key, on);
    }
  };
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    tree.addEventListener(type, pointer(on));
  }
  return { show, markFromMap };
}
// The lists of the card (12e): the neighbours (14a), "Uses", "Used by",
// and "Entry points and pages".

// A section: a heading, with a count in a chip, then its content.
function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : element('span', 'count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The neighbours of a part S (07b): the lines of now of the level of its
// parent, and the parts at depth 2 or more of the impact walk.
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
  const link = element('button', `part-link ${cls}`, [element('span', 'link-kind', part.word), ' ', part.label], { type: 'button' });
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
    rows.length > 0 ? element('ul', 'neighbours', rows) : element('p', 'none-here', 'None in this picture.'),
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

// "Entry points and pages" of the part and its parts inside (D33, D111),
// or null.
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
  const rows = items.sort(itemOrder).map(({ item, owner, page, change }) => element('li', 'entry', [
    element('div', 'entry-head', [
      element('span', 'badge entry-badge', page ? 'Page' : badges.get(item.interface) || item.interface),
      element('span', 'entry-label', item.label),
      owner !== part && [' · ', partLink(owner, 'owner', world.go)],
      change && element('span', `item-chip m-${change}`, change),
    ]),
    element('div', 'entry-place', placeNode(world.links, item.place, change === 'removed')),
  ]));
  // The first 30 items, then the rest behind `and N more` (D314).
  return section('entries', 'Entry points and pages', items.length, [
    element('ul', 'entry-list', rows.slice(0, 30)),
    rows.length > 30 && element('details', 'more-items', [element('summary', null, `and ${rows.length - 30} more`), element('ul', 'entry-list', rows.slice(30))]),
  ]);
}
// "Used for" of an outside service, a web address and a database (22d,
// D322, D325): each part that uses it, by the path of its parent, with the
// description of the part and how the code reaches it.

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
    user.description ? element('p', 'doc', withCode(user.description.summary)) : element('p', 'no-description', 'no description in the code'),
    element('div', 'how', withCode(foundWords({ insideCount: 0 }, found.get(user.name)))),
  ]);
  const list = [...groups].sort(([a], [b]) => codeOrder(a, b)).map(([path, group]) => {
    // Two or more rows with no description are one line.
    const bare = group.filter((user) => !user.description);
    const fold = bare.length > 1;
    const shown = fold ? group.filter((user) => user.description) : group;
    const more = fold && `${bare.length}${shown.length > 0 ? ' more' : ''} ${foldWord(bare)}${path && ` in \`${path}\``} with no description in the code`;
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

// The folder that a code part holds ('' is the root), or null (12d):
// `a/b` for the module `a/b.rs` or `a/b/mod.rs`.
function heldFolder(part) {
  if (part.role === 'app' || isFolderPart(part)) return partFolder(part).join('/');
  return part.code.line === null ? part.code.path.replace(/(\/mod)?\.rs$/, '') : null;
}

// The part of a place: the part of that file, else the part with the
// deepest folder that holds it; or null.
function ownerOf(place, parts) {
  let owner = null;
  let depth = -1;
  for (const part of parts.values()) {
    if (!isCode(part)) continue;
    if (part.code.path === place.path && part.code.line === null) return part.name;
    const folder = heldFolder(part);
    if (folder === null || (folder !== '' && !place.path.startsWith(`${folder}/`))) continue;
    const d = folder === '' ? 0 : folder.split('/').length;
    if (d > depth) [owner, depth] = [part.name, d];
  }
  return owner;
}

// Part name → [{ text, places }] for each entry of `notLookedFor` with a
// place; `notLookedFor` is sorted by text.
function limitsOf(notLookedFor, parts) {
  const all = new Map();
  for (const item of notLookedFor) {
    const owner = item.place && ownerOf(item.place, parts);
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
  const button = element('button', primary ? 'card-button primary' : 'card-button', text, { type: 'button' });
  button.addEventListener('click', (event) => action(event.detail === 0));
  return button;
}

// The head. `box` is the box of the part on the drawing: it has the words
// of the mark and says if the part is outside or open.
function cardHead(part, removed, box, world) {
  // The name first, then the kind line under it (D270); the box keeps the
  // kind word above the name.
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

// "Facts" of a part that is not code, or "What it does" of a code part with the age
// of its description (12e, D52, D117, D147).
function aboutSection(part, removed, world) {
  if (!isCode(part)) {
    const facts = storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, element('code', null, value)]));
    return section('about', 'Facts', null, facts.length > 0 ? element('ul', 'facts-list', facts) : element('p', 'none-here', 'None.'));
  }
  const text = part.description;
  const content = [];
  // An app with an output is built from a manifest that can have a text, so
  // its card names the source of each text (D117).
  if (!text) content.push(element('p', 'no-description', 'No description in the code. The description of a part is its doc comment.'));
  else if (part.role !== 'app' || part.outputs.length === 0) content.push(text.docComment ? docText(text.docComment.text) : null);
  else {
    const manifest = text.manifestDescription;
    for (const [from, block] of [[manifest && `From ${manifest.file}`, manifest], ['From the doc comment', text.docComment]]) {
      if (block) content.push(element('div', 'text-block', [element('div', 'text-from', from), docText(block.text)]));
    }
  }
  const age = text && !removed ? world.ages.get(part.name) : null;
  if (ageWords(age)) {
    const changed = world.view === 'change' && world.change && world.change.part(part.name);
    content.push(element('p', changed && changed.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age),
      age.commit ? { title: age.commit } : null));
  }
  const quiet = removed ? null : leftOutLine(world.leftOut.get(part.name) || []);
  if (quiet) content.push(element('p', 'left-out', quiet));
  if (removed) content.push(element('p', 'removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`));
  return section('about', 'What it does', null, content);
}

// The sections, in the order of the small card; the large card puts
// "Uses" and "Used by" in the second column.
function cardSections(part, removed, world) {
  const left = [part.folder ? insideSection(part, world) : aboutSection(part, removed, world)];
  // "Used for" comes first: what the app uses the service for (D322).
  if (!removed && (part.role === 'outside' || part.role === 'data')) left.unshift(usedForSection(part, world));
  const unknown = NOT_KNOWN[part.role];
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
    element('div', null, placeNode(world.links, part.code, removed)),
    element('p', 'stable-name', [part.folder ? 'Name: ' : 'Stable name: ', element('code', null, part.name)]),
  ]));
  if (!removed) left.push(limitSection(world.limits.get(part.name), world.links));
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
// The button `Share position` of the modes `file` and `shared` (12f,
// D168): it copies the address (with the key in a shared page, 14e). The
// tip hides after 6 seconds.

function startCopy(button, tip, mode, position) {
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
// the bytes, and draws the snapshot; else one message of 14e.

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
// The button `Share` of a local page (12f, 14c; D192 to D195): one click
// locks the snapshot (14d), sends only the locked bytes, copies the link
// and offers the delete. The key is only in the link. No request before
// the click (12g).

// The largest locked share (14b), the days of a share (14c), the time
// that the page waits for the service, and the key of the kept tokens.
const SEND_LARGEST = 2097152;
const SEND_DAYS = 30;
const SEND_WAIT = 60000;
const SEND_RECORD = 'ikarita.shares';
const SEND_ID = /^[A-Za-z0-9_-]{22}$/;
const SEND_TOKEN = /^[A-Za-z0-9_-]{43}$/;
const SEND_TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/;

// The address of the share service of the page, or null: the page of
// `open --out` and the view of the service have none (D192).
function sendService() {
  const meta = document.querySelector('meta[name="ikarita-share-service"]');
  return meta ? meta.content : null;
}

// A failure of a share, by the name of its reason (`sendReason`).
function sendFailure(name, detail) {
  const error = new Error(name);
  error.detail = detail;
  return error;
}

// Bytes as base64url with no padding (RFC 4648, section 5).
function base64urlText(bytes) {
  let text = '';
  for (let at = 0; at < bytes.length; at += 3) {
    const n = (bytes[at] << 16) | ((bytes[at + 1] || 0) << 8) | (bytes[at + 2] || 0);
    const count = Math.ceil((Math.min(3, bytes.length - at) * 8) / 6);
    for (let c = 0; c < count; c += 1) text += BASE64URL[(n >> (18 - 6 * c)) & 63];
  }
  return text;
}

// The snapshot of a share (14c, step 3): the data block with the mode
// `shared`. Only the head changes, and it is checked.
function sharedSnapshot(position) {
  const block = document.getElementById('ikarita-data').textContent;
  const text = block.replace(/\\\\|\\u003c/g, (found) => (found === '\\u003c' ? '<' : found));
  const data = JSON.parse(text);
  const head = (mode, start) => JSON.stringify({
    snapshot: data.snapshot, made: data.made, mode, repository: data.repository,
    commit: data.commit, uncommitted: data.uncommitted, start,
  }).slice(0, -1);
  const local = head(data.mode, data.start);
  if (!text.startsWith(local)) throw sendFailure('page');
  return `${head('shared', position)}${text.slice(local.length)}`;
}

// The steps 4 and 5 of the lock (14d): AES-256-GCM with the data `IKS1`,
// then magic + nonce + ciphertext + tag.
async function sealShare(compressed, key, nonce) {
  const magic = new Uint8Array(LOCK_MAGIC);
  const aesKey = await crypto.subtle.importKey('raw', key, 'AES-GCM', false, ['encrypt']);
  const sealed = new Uint8Array(await crypto.subtle.encrypt(
    { name: 'AES-GCM', iv: nonce, additionalData: magic, tagLength: 128 }, aesKey, compressed,
  ));
  const locked = new Uint8Array(LOCK_HEADER + sealed.length);
  locked.set(magic);
  locked.set(nonce, magic.length);
  locked.set(sealed, LOCK_HEADER);
  return locked;
}

// The steps 1 to 6 of the lock (14d) with a new key and nonce, and raw
// DEFLATE with `CompressionStream`; the limits before any request.
async function lockShare(plain) {
  if (plain.length > LOCK_LARGEST_PLAIN) throw sendFailure('too-large');
  const key = crypto.getRandomValues(new Uint8Array(32));
  const nonce = crypto.getRandomValues(new Uint8Array(12));
  const compressed = await throughStream(new CompressionStream('deflate-raw'), plain, Infinity);
  const locked = await sealShare(compressed, key, nonce);
  if (locked.length > SEND_LARGEST) throw sendFailure('too-large');
  return { key, locked };
}

// A request to the share service: no cookie, cache, redirect or
// referrer; a stop after 60 s. Gives the status and the JSON or null.
async function askService(service, path, init) {
  const signal = typeof AbortSignal.timeout === 'function' ? AbortSignal.timeout(SEND_WAIT) : undefined;
  let response;
  try {
    response = await fetch(`${service}${path}`, {
      ...init, credentials: 'omit', cache: 'no-store', redirect: 'error', referrerPolicy: 'no-referrer', signal,
    });
  } catch (error) {
    throw sendFailure(error && error.name === 'TimeoutError' ? 'timeout' : 'network');
  }
  const body = await response.json().catch(() => null);
  return { status: response.status, body };
}

// The failure of an answer that is not the expected one.
function refusal(status, body) {
  if (status === 429) return sendFailure('too-many');
  const error = body && body.error;
  const message = error && typeof error.message === 'string' ? error.message.slice(0, 300) : '';
  return message ? sendFailure('refused', message) : sendFailure('answer');
}

// The whole share (14c, steps 3 to 9, in the browser): lock, send, keep
// the token. Gives the link with the key and the position.
async function shareMap(service, position) {
  const subtle = globalThis.crypto && crypto.subtle;
  if (!subtle || typeof CompressionStream !== 'function' || typeof fetch !== 'function') throw sendFailure('browser');
  const { key, locked } = await lockShare(new TextEncoder().encode(sharedSnapshot(position)));
  const token = base64urlText(crypto.getRandomValues(new Uint8Array(32)));
  const digest = new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(token)));
  const { status, body } = await askService(service, SHARES_ROUTE.slice(0, -1), {
    method: 'POST',
    headers: {
      'Content-Type': 'application/octet-stream',
      'ikarita-Version': '0.1.0-alpha.8',
      'ikarita-Days': String(SEND_DAYS),
      'ikarita-Delete-Hash': Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join(''),
    },
    body: locked,
  });
  if (status !== 201) throw refusal(status, body);
  if (!body || !SEND_ID.test(body.id) || body.url !== `${service}/s/${body.id}` || !SEND_TIME.test(body.expires)) {
    throw sendFailure('answer');
  }
  const kept = keepToken({ id: body.id, service, token, expires: body.expires });
  return { link: `${body.url}#k=${base64urlText(key)}${position === '' ? '' : `&${position}`}`, ...body, token, kept };
}

// The kept delete tokens (D194), never the key. Another local file can
// write this list, so each item is checked.
function keptTokens() {
  let list;
  try {
    list = JSON.parse(localStorage.getItem(SEND_RECORD) || '[]');
  } catch (error) {
    list = [];
  }
  const now = Date.now();
  return (Array.isArray(list) ? list : []).filter((item) => item && SEND_ID.test(item.id)
    && typeof item.service === 'string' && SEND_TOKEN.test(item.token)
    && SEND_TIME.test(item.expires) && Date.parse(item.expires) > now);
}

// Writes the list with one more item, or one item less; false when the
// browser keeps nothing (a private window).
function keepToken(added, removedId) {
  try {
    const list = keptTokens().filter((item) => item.id !== removedId);
    if (added) list.push(added);
    localStorage.setItem(SEND_RECORD, JSON.stringify(list));
    return true;
  } catch (error) {
    return false;
  }
}

// Copies the link in the click itself (a `ClipboardItem` with a
// promise), so Safari and Firefox keep its activation; else `writeText`.
function copyLater(linkPromise) {
  const clipboard = navigator.clipboard;
  try {
    if (clipboard && typeof clipboard.write === 'function' && typeof ClipboardItem === 'function') {
      const blob = linkPromise.then((link) => new Blob([link], { type: 'text/plain' }));
      blob.catch(() => {});
      return clipboard.write([new ClipboardItem({ 'text/plain': blob })]);
    }
  } catch (error) {
    // The fallback below.
  }
  return linkPromise.then((link) => clipboard.writeText(link));
}

// The short line of the reason of a failure.
function sendReason(error, service) {
  const reasons = {
    network: `The page could not reach the share service at ${service}.`,
    timeout: `The share service at ${service} did not answer in 60 seconds.`,
    'too-many': 'The share service got too many requests from this address. Wait 60 seconds, then try again.',
    refused: `The share service refused it: ${error.detail}`,
    answer: `The share service at ${service} did not give a correct answer.`,
    'too-large': 'The map is too large to share: the locked map is larger than 2 MiB.',
    browser: 'This browser cannot lock the map: it needs the Web Crypto API and CompressionStream.',
  };
  return reasons[error && error.message] || 'The page could not read its map.';
}

// The command that shares the map at the position (14c).
function shareCommand(service, position) {
  const where = position === '' ? '' : ` '${position}'`;
  return `ikarita share${where}${service === 'https://ikarita.dev' ? '' : ` --service ${service}`}`;
}

// The button and its message under the bar.
function startSend(button, tip, service, position) {
  button.lastChild.nodeValue = 'Share';
  button.title = `Share a link to this map at this position: the page locks the map and sends only the locked map to ${service}`;
  let busy = false;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
  };
  const action = (words, act) => {
    const node = element('button', 'tool', words, { type: 'button' });
    node.addEventListener('click', act);
    return node;
  };
  const actions = (...buttons) => element('div', 'tip-actions', [...buttons, action('Close', () => { tip.hidden = true; })]);
  const line = (words) => element('div', 'tip-line', words);

  async function remove(shared, node) {
    node.disabled = true;
    try {
      const { status, body } = await askService(service, `${SHARES_ROUTE}${shared.id}`, {
        method: 'DELETE', headers: { 'ikarita-Delete-Token': shared.token },
      });
      // A share that stopped or is gone is deleted too (14c, `unshare`).
      if (![204, 404, 410].includes(status)) throw refusal(status, body);
      keepToken(null, shared.id);
      show([element('strong', null, 'Link deleted.'), ' Nobody can open the map with it now.', actions()]);
    } catch (error) {
      show([element('strong', null, 'The link was not deleted.'), ' ', sendReason(error, service), deleteActions(shared)]);
    }
  }
  const deleteActions = (shared) => {
    const node = action('Delete link', () => remove(shared, node));
    return actions(node);
  };

  function showShared(shared, copied) {
    const field = element('input', 'tip-field', null, { type: 'text', readonly: '', 'aria-label': 'The link' });
    field.value = shared.link;
    show([
      ...(copied
        ? [element('strong', null, 'Link copied.'), ' Each person who has this link can open the map.']
        : [element('div', null, 'The browser did not copy the link. Copy it from here.'), field]),
      line(`The link stops on ${shared.expires.slice(0, 10)} ${shared.expires.slice(11, 16)} UTC.`),
      shared.kept ? null : line('This browser did not keep the delete key: only this message can delete the link.'),
      deleteActions(shared),
    ].filter(Boolean));
    if (!copied) {
      field.focus();
      field.select();
    }
  }

  button.addEventListener('click', () => {
    if (busy) return;
    busy = true;
    button.setAttribute('aria-busy', 'true');
    const text = position();
    const sharing = shareMap(service, text);
    const copied = copyLater(sharing.then((shared) => shared.link)).then(() => true, () => false);
    show([`Locking the map and sending it to ${service}…`]);
    sharing.then(async (shared) => showShared(shared, await copied), (error) => show([
      element('strong', null, 'The map was not shared.'), ' ', sendReason(error, service),
      line('To share it, run:'), element('code', 'tip-command', shareCommand(service, text)), actions(),
    ])).finally(() => {
      busy = false;
      button.removeAttribute('aria-busy');
    });
  });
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
  const byId = (id) => document.getElementById(id);
  // The folders as parts of the page (20a), with the role `folder`; the
  // tree keeps the parts of the map data (12d).
  const held = new Map(data.folders.flatMap((folder) => folder.items.map((item) => [item, folder.name])));
  for (const level of data.levels) {
    for (const place of level.open && level.open.startsWith('dir:') ? level.places.boxes : []) {
      if (place.removed && place.band === 'code' && !held.has(place.part)) held.set(place.part, level.open);
    }
  }
  const lift = (part) => [part.name, held.has(part.name) ? { ...part, parent: held.get(part.name) } : part];
  const folders = data.folders.map((folder) => [folder.name, {
    name: folder.name, role: 'folder', word: 'folder', label: folder.label, parent: folder.holder, folder,
    outputs: [], tags: [], entryPoints: [], pages: [], code: { path: folder.path, line: null },
  }]);
  const parts = new Map([...data.now.parts.map(lift), ...folders]);
  const change = readChange(data);
  const removed = new Map((change ? change.removedParts : []).map(lift));
  const counts = new Map(data.change ? data.change.folders.map((item) => [item.folder, item]) : []);
  const drawn = new Map([...parts, ...removed]);
  const levels = new Map(data.levels.map((level) => [level.open === null ? '' : level.open, level]));
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'facts', 'size', 'legend'].map(byId), cardSized);
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null };
  let impact = null;
  let pendingFit = false;
  let hovered = null;
  // The box that the last click opened: Escape goes back to it (D243).
  let clicked = null;

  const levelOf = (open) => levels.get(open === null ? '' : open);
  // The level of now of a removed part, and its highest removed ancestor, whose box is there (12f).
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
      || levelOf(open).places.boxes.some((place) => place.part === name && (view === 'change' || !place.changeOnly))),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, levelOf(state.open).places);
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
  const through = (name) => onlyFolder(name, levels, parts, state.view === 'change');
  // Opens a part. A click on a box goes through each folder that is the
  // only content (D243); a step of the path shows `exact`ly that part.
  function openLevel(name, keyboard, exact) {
    if (!levelOf(name)) return;
    let open = name;
    while (!exact && through(open) !== null) open = through(open);
    go({ ...state, open, sel: null }, { clicked: name });
    if (keyboard) focusBox(open);
  }
  // The box that Escape goes back to: the one that the person clicked,
  // else the highest one that a click goes through to the open part.
  function boxAbove() {
    if (clicked !== null) return clicked;
    let box = state.open;
    const parent = () => (parts.get(box) || { parent: null }).parent;
    while (parent() !== null && parent() !== data.homeOpen && through(parent()) === box) box = parent();
    return box;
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
    limits: limitsOf(data.now.notLookedFor, parts),
    leftOut: (data.now.leftOut || []).reduce((all, item) => all.set(item.app, [...(all.get(item.app) || []), item]), new Map()),
    // A related part in the card: its box in the view, else the part (12e).
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
  };
  const plain = (all) => new Map(all.map((part) => [part.name, part]));
  const tree = makeTree(byId('aside'), {
    repository: data.repository, parts: plain(data.now.parts), removed: plain(change ? change.removedParts : []), open: openLevel, markOf: treeMark,
    isBox: (key) => levels.has(key) && key.startsWith('dir:'),
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), state.view === 'change') > 0,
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
    drawLevel(svg, { level, parts: drawn, levels, relations: data.now.relations, view: state.view, counts, texts, open: openLevel, go: pathActions.go }, entering);
    document.title = `ikarita — ${texts.join(' › ')}`;
    // A part that the view does not show is not selected (12f).
    if (state.sel !== null && boxesOf(svg, state.sel).length === 0) state.sel = null;
    if (state.view === 'change') paintChange(svg, changeMarks(change, level, parts, levels), frameOf(level.places, true));
    showFacts(byId('facts'), level, legendButton, data.now.notRead || []);
    showLegendFor();
    const picture = pictureOf(placesOf(level, state.view === 'change'), state.view === 'change');
    camera.setPicture(picture.width, picture.height);
    if (focused) focusBox(focused.dataset.part);
    if (hovered !== null) lightPart(svg, hovered, true);
  }

  // The move that shows the selected box left of the small card (12b, "Showing a box").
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
    // A new view, and a card that opens or closes, fit again while the
    // picture is at its automatic fit (12b, "The fit"; D171, D326).
    if (level || (view && camera.isAutomatic()) || camera.roomChanged()) fit();
    else if (chosen) showSelectedBox();
    writeAddress(canonical(state, data.homeOpen), !how.replace && (level || view));
    if (view && !level) motionAfter(svg, before);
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
      const before = boxAbove();
      const parent = parts.get(before) ? parts.get(before).parent : null;
      go({ ...state, open: levelOf(parent) && parent !== null ? parent : null, sel: null });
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
  // A new window size fits again at the automatic fit; else the scale and the place stay (D171).
  window.addEventListener('resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  window.addEventListener('popstate', () => readAddress(false));
  window.addEventListener('hashchange', () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  // A local page shares to its service; the other pages copy the link.
  const service = data.mode === 'local' ? sendService() : null;
  const here = () => canonical(state, data.homeOpen);
  if (service) startSend(byId('share'), byId('tip'), service, here);
  else startCopy(byId('share'), byId('tip'), data.mode, here);
  svg.hidden = false;
  byId('size').hidden = false;
  readAddress(true);
}

startGround();
// The view of the share service has no data block (16a): a shared page (14e).
if (document.getElementById('ikarita-data') === null) startShared();
else {
  const data = readData();
  if (data === null) showError('The data in this page cannot be read. Run "ikarita open" again.');
  else startMap(data);
}
})();
