/* ikarita 0.1.0-alpha.67 (https://github.com/ikarita-dev/ikarita) wrote this page. Its script and its style have the licence MIT OR Apache-2.0. The map in it belongs to the owner of the repository. */
"use strict";
(function () {

let atServer = null;

const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

function append(node, content) {
  if (Array.isArray(content)) for (const item of content) append(node, item);
  else if (content !== undefined && content !== null && content !== false) node.append(content);
  return node;
}

function filled(node, attributes, content) {
  for (const [key, value] of Object.entries(attributes || {})) put(node, key, String(value));
  return append(node, content);
}

function element(tag, className, content, attributes) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  return filled(node, attributes, content);
}
const [span, div, para, li, ul] = ['span', 'div', 'p', 'li', 'ul'].map((tag) => (...rest) => element(tag, ...rest));
const [strong, coded] = ['strong', 'code'].map((tag) => (content) => element(tag, null, content));

const hasPlace = (places, name) => places?.some((place) => place.part === name);

function breakable(text, after = /(?<=\/)/) {
  return text.split(after).map((piece, at) => [at > 0 && element('wbr'), piece]);
}

const dotted = (words) => words.filter(Boolean).join(' · ');

const addTo = (all, key, item) => all.set(key, [...(all.get(key) || []), item]);

const svgNode = (tag, attributes, content) => filled(document.createElementNS(SVG_NAMESPACE, tag), attributes, content);

const pathNode = (cls, d) => svgNode('path', { class: cls, d });
const titleNode = (words) => svgNode('title', null, words);

const noneHere = (words) => para('none-here', words);
const UNSAID = { 'aria-hidden': 'true' };

function actionButton(className, content, act, attributes) {
  const node = element('button', className, content, { type: 'button', ...attributes });
  on(node, 'click', act);
  return node;
}

function once(make) {
  let made;
  return () => (made ??= make());
}

const byId = (id) => document.getElementById(id);

const pick = (root, selector) => root.querySelector(selector);
const put = (node, name, value) => node.setAttribute(name, value);
const rectOf = (node) => node.getBoundingClientRect();

const flag = (node, name, is = true) => node.classList.toggle(name, is);

const nodes = (root, selector) => [...root.querySelectorAll(selector)];

let later = null;
let isWhole = false;
function finish() {
  const work = later;
  later = null;
  const code = byId('later');
  if (code) {
    code.id = code.type = '';
    document.body.append(code);
    if (!isWhole) {
      showError('Part of this page did not start. Load it again.');
      throw new Error('later');
    }
  }
  work?.();
}

const on = (node, type, act, options) => node.addEventListener(type, (event) => {
  finish();
  act(event);
}, options);

function keep(key, value) {
  try {
    localStorage.setItem(key, value);
    return true;
  } catch {
    return false;
  }
}

function kept(key) {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function onHover(node, light) {
  ['mouseover', 'mouseout', 'focusin', 'focusout'].forEach((type, at) => on(node, type, light(at % 2 === 0)));
}

const plural = (count, one, many = `${one}s`) => count === 1 ? `1 ${one}` : `${count} ${many}`;

function withCode(text) {
  const pieces = String(text).split('`');
  if (pieces.length % 2 === 0) return [String(text)];
  return pieces.map((piece, index) => (index % 2 === 1 ? coded(piece) : piece))
    .filter((piece) => piece !== '');
}

function codeOrder(a, b) {
  const [x, y] = [[...a], [...b]];
  const at = x.findIndex((c, i) => c !== y[i]);
  return at === -1 || at >= y.length ? x.length - y.length : x[at].codePointAt(0) - y[at].codePointAt(0);
}
const byLabel = (a, b) => codeOrder(a.label, b.label);

const OUTPUT_WORDS = { worker: 'Worker', 'desktop-app': 'desktop app' };

const LEFT_OUT_WORDS = { stories: ['story', 'stories'], types: ['file of types', 'files of types'] };

function leftOutLine(items) {
  const words = items.map((item) => {
    return plural(item.files, ...(LEFT_OUT_WORDS[item.reason] || [item.reason.endsWith('s') ? item.reason.slice(0, -1) : `${item.reason} file`]));
  });
  return words.length > 0 ? `Not on the map: ${words.join(', ')}.` : null;
}

const INTERFACE_BADGES = ['REST', 'MCP', 'UTCP', 'CLI', 'Worker', 'Desktop'];

const FACT_WORDS = {
  worker: 'Worker',
  'wrangler-file': 'Wrangler file',
  schema: 'engine set in',
  'default-of': 'engine by default (the environment can change it)',
  variable: 'variable that these files read',
  'variable-by-name': 'variable with its name',
  schedule: 'schedule (UTC)',
  'local-schedule': 'schedule',
  'vercel-file': 'vercel.json',
  'shown-at': 'shown at (approximate)',
  urls: 'URLs',
};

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

const NOT_KNOWN_HOST = 'Whether the code calls this address in production. The map found the address as a text in the code.';

const FOUND_WORDS = {
  'cargo-dependency': 'Cargo dependency',
  'go-import': 'Go import',
  'use-line': '`use` line',
  path: 'path in the code',
  'runs-route': 'a route runs it',
  'shows-page': 'shows a page',
};

const spaced = (name) => name.replaceAll('-', ' ');

const isCode = (part) => part.role === 'app' || part.role === 'inside';

const hasFact = (part, name) => part.facts.find((fact) => fact.name === name);

const hasFiles = (part) => hasFact(part, 'files');

const pathOf = (part) => part.name.replace(/.*?:/, '');

const hasFacts = (part) => hasFiles(part) || hasFact(part, 'urls');

function outputWords(part) {
  const said = part.word.toLowerCase();
  return part.outputs.map((output) => OUTPUT_WORDS[output] || output)
    .filter((word) => !said.includes(word.toLowerCase()) && !(word === 'binary' && said.includes('program')));
}

function badgeWords(part) {
  const found = new Set(part.entryPoints.map((entry) => entry.interface));
  const said = new Set([part.word, ...outputWords(part)].join(' ').toLowerCase().split(/\s+/));
  const words = INTERFACE_BADGES.filter((word) => found.has(word.toLowerCase()) && !said.has(word.toLowerCase()));
  if (part.pages.length > 0) words.push('Page');
  return words;
}

const storeFacts = (part) => part.facts.map(({ name, value }) => [FACT_WORDS[name] || spaced(name), name === 'files' ? value.replace(/(\d) /g, '$1\u00a0') : value]);

function foundWords(line, direct, reads = []) {
  const words = [];
  for (const item of [...(direct ? direct.found : []), ...reads]) {
    const named = { binding: 'binding', 'served-folder': 'serves', 'served-folder-above': 'serves', package: 'package', consumes: 'takes messages from', runs: 'runs', address: 'address', calls: 'calls', 'calls-route': 'calls', 'calls-action': 'calls', constant: 'constant', 'class-name': 'class', 'reads-folder': 'reads', 'includes-template': 'includes', 'loads-script': 'loads', 'uses-setting': 'uses a setting of', 'sends-mail': 'sends the e-mail' }[item.fact];
    const word = named
      ? (item.name === null ? named : item.fact === 'constant' && item.name.includes(' ')
        ? `\`${item.name.replace(' ', '\u00a0')}\`` : `${named} \`${item.name}\``)
      : FOUND_WORDS[item.fact] || spaced(item.fact);
    if (!words.includes(word)) words.push(word);
  }
  let text = words.join(', ');
  if (line.insideCount > 0) {
    const inside = plural(line.insideCount, 'relation of a part inside', 'relations of parts inside');
    text = direct ? `${text}, and ${inside}` : [...words, inside].join(', ');
  }
  return text;
}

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

function eachNumber(runs, act) {
  for (let at = 0; at < runs.length; at += 2) for (let number = runs[at]; number <= runs[at + 1]; number += 1) act(number);
}

const NO_ADDRESSES = 'The map does not know the addresses for this framework yet.';

function readWays({ ways = [], wayLimits = [], wayStarts = [], wayPieces = [], tableHomes = [] }) {
  const [routes, code, joins] = [new Map(), new Map(), new Map()];
  const joinsOf = (number) => joins.get(number) || [];
  for (const [path, lines, functions, [wayIn, through]] of ways) {
    eachNumber(wayIn, (number) => joins.set(number, [{ path, line: null, joins: true }, ...joinsOf(number)]));
    eachNumber(through, (number) => joins.set(number, [...joinsOf(number), { path, line: null, joins: true }]));
    for (const [line, runs] of lines) eachNumber(runs, (number) => routes.set(number, { path, line }));
    for (const [name, line, runs] of functions) eachNumber(runs, (number) => code.set(number, { path, name, line }));
  }
  return { ways, routes, joinsOf, code, starts: new Map(wayStarts), pieces: wayPieces, homes: new Map(tableHomes.flatMap(([folder, names]) => names.map((name) => [name, folder]))), limits: new Map(wayLimits.map(([app, leftOut, builders]) => [app, { leftOut, builders }])) };
}

const CODE_BASE = /^https:\/\/github\.com\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\/blob\/[0-9a-f]{40}\/$/;

function percent(text, keep) {
  let out = '';
  for (const byte of new TextEncoder().encode(text)) {
    const c = String.fromCharCode(byte);
    out += keep.test(c) ? c : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }
  return out;
}

function readLinks(data) {
  const links = data.codeLinks || {};
  const base = (text) => (CODE_BASE.test(text) ? text : null);
  return { now: base(links.now), before: base(links.before), notCommitted: new Set(links.notCommitted || []) };
}

const codeLink = (text, attributes, look = 'place link') => element('a', look, text, { ...attributes, target: '_blank', rel: 'noopener noreferrer' });

const isFolder = (path) => /^$|\/$/.test(path);

function codeHref(links, { path, line }, before) {
  const base = before ? links.before : links.now;
  if (!base || /(^|\/)\.\.?(\/|$)/.test(path) || (!before && links.notCommitted.has(path))) return null;
  return `${isFolder(path) ? base.replace('/blob/', '/tree/') : base}${path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/')}${line === null ? '' : `#L${line}`}`;
}

const outSign = () => span('out', '↗', { role: 'img', 'aria-label': 'Opens on GitHub in a new tab' });

const CHANGE_MARKS = {
  new: { cls: 'm-new', word: '+ new' },
  changed: { cls: 'm-changed', word: '~ changed' },
  removed: { cls: 'm-removed', word: '− removed' },
  'may-be-affected': { cls: 'm-affected', word: '! may be affected' },
};
const CHANGED_INSIDE = '~ changed inside';
const NOT_UPDATED = 'description not updated';

const SUMMARY = ['new', 'changed', 'removed', 'mayBeAffected'];
function countNode(counts, key, cls) {
  const mark = CHANGE_MARKS[key] || CHANGE_MARKS['may-be-affected'];
  return span(cls + mark.cls, mark.word.replace(' ', `${counts[key]} `));
}

const USED_BY = '▲ used by';
const USES = '▼ uses';

function changeMark(change, levelChange, name) {
  const box = levelChange?.boxes.find((item) => item.part === name);
  if (!box || !CHANGE_MARKS[box.mark]) return null;
  const mark = { ...CHANGE_MARKS[box.mark] };
  const part = change.part(name);
  if (box.mark === 'changed' && (part ? part.change !== 'changed' : name.startsWith('dir:'))) mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part?.descriptionNotUpdated) mark.stale = true;
  return mark;
}

function levelAbove(name, parts, levels) {
  for (let up = name; up !== null;) {
    up = (parts.get(up) || { parent: null }).parent;
    const level = levels.get(up ?? '');
    if (hasPlace(level?.boxes, name)) return level;
  }
  return null;
}

function changeMarks(change, level, parts, levels) {
  const boxes = new Map();
  const lines = new Map();
  const result = { boxes, lines, open: null };
  if (!change) return result;
  const here = change.level(level.open);
  for (const place of level.boxes) {
    const mark = changeMark(change, here, place.part);
    if (mark) boxes.set(place.part, mark);
  }
  for (const line of here ? here.lines : []) lines.set(lineKey(line.from, line.to), line.change);
  const { open } = level;
  if (open !== null) {
    const above = levelAbove(open, parts, levels);
    if (above) result.open = changeMark(change, change.level(above.open), open);
  }
  return result;
}

function framesOf({ open, boxes, lines }, parts) {
  if (parts.get(open)?.role === 'app') return new Map();
  const ends = [...new Set(lines.flatMap((line) => [line.from, line.to]))];
  return new Map(boxes.filter((place) => place.look === 'frame' || (place.band !== 'code' && place.name?.endsWith('/')))
    .map(({ part }) => [part, ends.filter((name) => name !== part && isIn(parts, name, part))]).filter(([, names]) => names.length > 0));
}

const walkLines = (lines) => lines.map(({ from, to, walk }) => ({ from, to, ...walk, key: lineKey(from, to) }));
const walkSeeds = (level, name) => [name, ...level.boxes.filter((place) => place.part === name).map((place) => place.walk)];

function walkFrom(seeds, lines, forward, frames) {
  const depth = new Map(seeds.map((name) => [name, 0]));
  let front = seeds;
  while (front.length > 0) {
    const next = [];
    const reached = new Set(front);
    for (const line of lines) {
      const [a, b] = forward ? [line.from, line.to] : [line.to, line.from];
      if (reached.has(a) && !depth.has(b) && !(depth.get(a) && frames.has(a))) {
        depth.set(b, depth.get(a) + 1);
        next.push(b);
      }
    }
    front = next;
  }
  for (const name of seeds) depth.delete(name);
  return depth;
}

function impactMarks(level, selected, parts) {
  const now = level.boxes;
  const frames = framesOf(level, parts);
  const folder = level.flow && now.find((place) => place.look === 'frame' && place.text);
  let seeds;
  if (selected !== null && selected === level.open) {
    seeds = [selected, folder?.walk ?? selected, ...insideBoxes(level).filter((place) => !level.request || place.band === 'code').map((place) => place.part)];
  } else if (hasPlace(now, selected)) {
    seeds = [...walkSeeds(level, selected), ...(frames.get(selected) || [])];
  } else {
    return null;
  }
  const lines = walkLines(level.lines);
  const uses = walkFrom(seeds, lines, true, frames);
  const usedBy = walkFrom(seeds, lines, false, frames);
  const boxes = new Map();
  for (const [name, d] of uses) boxes.set(name, { uses: true, direct: d === 1 });
  for (const [name, d] of usedBy) {
    const other = boxes.get(name);
    if (other?.direct && d > 1) continue;
    boxes.set(name, { uses: false, direct: d === 1 });
  }
  if (folder && insideBoxes(level).some((place) => place.look && boxes.get(place.part)?.direct)) boxes.delete(folder.walk);
  const stands = new Set([...frames].filter(([, names]) => names.some((name) => boxes.has(name))).map(([name]) => name));
  for (const name of stands) if (frames.get(name).some((own) => boxes.has(own) && hasPlace(now, own))) for (const all of [boxes, uses, usedBy]) all.delete(name);
  const inside = (name) => isIn(parts, name, selected);
  for (const name of boxes.keys()) if (inside(name)) boxes.delete(name);
  const own = new Set(seeds);
  const marks = new Map();
  for (const line of lines) {
    const both = (names) => names.has(line.from) && names.has(line.to);
    const from = own.has(line.from);
    const direct = from || own.has(line.to);
    if (!both(own) && (direct || both(usedBy) || both(uses))) marks.set(line.key, { uses: direct ? from : !both(usedBy), direct });
  }
  return { seeds: own, inside: (name) => inside(name) || stands.has(name), boxes, lines: marks, usedBy, uses, walked: lines, folder, nameOf: (name) => (level.full || level).boxes.find((place) => place.walk === name)?.name ?? parts.get(name).label };
}

function wayTo({ boxes: marks, uses, usedBy, seeds, walked }, name) {
  const mark = marks.get(name);
  const depth = mark?.uses ? uses : usedBy;
  const at = (part) => (seeds.has(part) ? 0 : depth.get(part));
  const boxes = new Set([name]);
  const lines = new Set();
  const names = [name];
  for (const box of mark ? boxes : []) {
    for (const line of walked) {
      const [near, far] = mark.uses ? [line.from, line.to] : [line.to, line.from];
      if (far !== box || at(near) !== at(far) - 1) continue;
      lines.add(line.key);
      boxes.add(near);
      if (names.at(-1) === box) names.push(near);
    }
  }
  return { boxes, lines, names: mark?.uses ? names.reverse() : names };
}

const impactWord = (mark) => `${mark.uses ? USES : USED_BY} · ${mark.direct ? 'direct' : 'indirect'}`;

function comparedWords(compared, uncommitted) {
  const short = (compared.commit || '').slice(0, 7);
  const nothing = {
    'first-commit': 'HEAD is the first commit.',
    shallow: 'the parent of HEAD is not in this clone (a shallow clone).',
    'no-commit': 'the repository has no commit yet.',
  }[compared.case];
  if (nothing) return `Nothing to compare: ${nothing}`;
  const words = {
    look: `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`,
    parent: `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`,
    since: `Compared with ${compared.since}.`,
  }[compared.case];
  if (!words) return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  return uncommitted ? words + ' The map of now includes changes that are not committed.' : words;
}

function markInTree(name, view, change, removed, impact) {
  const item = view === 'change' && change?.part(name);
  const kind = item?.change ? item.change : (view === 'change' && removed.has(name) && 'removed');
  if (CHANGE_MARKS[kind] && kind !== 'may-be-affected') return { ...CHANGE_MARKS[kind], sign: CHANGE_MARKS[kind].word[0], light: false };
  if (item?.changedInside) return { cls: 'm-changed', word: CHANGED_INSIDE, sign: '~', light: true };
  const mark = view === 'impact' && impact?.boxes.get(name);
  return mark && { cls: mark.uses ? 'i-uses' : 'i-usedby', word: impactWord(mark), sign: mark.uses ? '▼' : '▲', light: !mark.direct };
}

const SIGN_MARKS = { '+': 'new', '?': 'new', '~': 'changed', '-': 'removed' };

function folderMark(view, marks) {
  if (marks.length === 0) return null;
  if (view === 'change') return { cls: 'm-changed', word: `${CHANGED_INSIDE} this folder`, sign: '~', light: true };
  const [usedBy, uses] = ['i-usedby', 'i-uses'].map((cls) => marks.some((mark) => mark.cls === cls));
  return {
    cls: usedBy ? 'i-usedby' : 'i-uses',
    word: `${[usedBy && USED_BY, uses && USES].filter(Boolean).join(', ')} · inside this folder`,
    sign: `${usedBy ? '▲' : ''}${uses ? '▼' : ''}`,
    light: true,
  };
}

function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return CHANGE_MARKS[own];
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE } : null;
}

const SNAPSHOT_VERSION = 21;
const MAP_FORMAT = 10;

const picturesOf = (level) => [level, level.change, level.full, level.full?.change].filter(Boolean);

const firstLevel = ({ levels, homeOpen }) => levels.find((level) => level.open === homeOpen);

function readLevels({ now, levels }, some = levels) {
  const name = (at) => (typeof at === 'number' ? now.parts[at].name : at);
  for (const level of some) {
    const once = (make) => {
      const seen = [];
      const known = (at) => {
        if (!seen[at]) throw new Error();
        return seen[at];
      };
      return (list) => list.map((item) => known(typeof item === 'number' ? item : seen.push(make(item, known)) - 1));
    };
    const read = {
      parts: (list) => list.map(name),
      boxes: once((item, known) => (item.length ? { ...known(item[0]), x: item[1], y: item[2] } : { ...item, part: name(item.part) })),
      lines: once(([from, to, direct, insideCount, kind, path, x, y, word]) => ({
        from: name(from), to: name(to), direct, insideCount, path, word, arrow: { x, y, direction: ['up', 'right', 'down', 'left'][kind & 3] },
        quiet: kind & 4, removed: kind & 8, exact: !(kind & 16),
      })),
    };
    for (const own of picturesOf(level)) {
      for (const key in read) if (own[key] || own === level) own[key] = read[key](own[key]);
      if (own !== level) Object.assign(own, { ...(own === level.full?.change ? level.full : level), ...own, change: own.change, full: null });
    }
  }
}

function knownSnapshot(data) {
  const known = data?.snapshot === SNAPSHOT_VERSION && data.now?.format === MAP_FORMAT;
  if (known) readLevels(data, [firstLevel(data)]);
  return known;
}

let savedData = null;
const dataText = () => savedData || byId('ikarita-data').textContent;

function readData() {
  const block = byId('ikarita-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch {
    return null;
  }
}

function showError(message) {
  flag(byId('main'), 'no-aside', false);
  byId('aside').hidden = false;
  byId('note').hidden = true;
  for (const id of ['map', 'facts', 'size', 'parts', 'path', 'views', 'share']) put(byId(id), 'hidden', '');
  const box = div('error', [
    element('h1', null, 'The map cannot be opened'),
    para(null, message),
  ]);
  put(box, 'role', 'alert');
  byId('stage').append(box);
}

const showUnread = () => showError('The data in this page cannot be read. Run "ikarita open" again.');

function startData() {
  const data = readData();
  if (data === null) showUnread();
  else startMap(data);
}

const LOCK_MAGIC = [0x49, 0x4b, 0x53, 0x31];
const LOCK_LARGEST_PLAIN = 33554432;

const SHARES_ROUTE = '/api/v1/shares/';

const lockFailure = () => new Error('wrong-key');

const joined = async (pieces) => new Uint8Array(await new Blob(pieces).arrayBuffer());

async function throughStream(stream, input, largest) {
  const writer = stream.writable.getWriter();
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
  return joined(chunks);
}

const LOCK_SMALLEST = 32;
const LOCK_HEADER = 16;
const BASE64URL = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

function lockFeatures() {
  try {
    const subtle = globalThis.crypto && globalThis.crypto.subtle;
    if (!subtle || typeof subtle.importKey !== 'function' || typeof subtle.decrypt !== 'function') return false;
    if (typeof DecompressionStream !== 'function' || typeof TextDecoder !== 'function') return false;
    new DecompressionStream('deflate-raw');
    return true;
  } catch {
    return false;
  }
}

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

function keyFromText(text) {
  if (typeof text !== 'string' || text.length !== 43) return null;
  return base64urlBytes(text);
}

const inflateRaw = (compressed) => throughStream(new DecompressionStream('deflate-raw'), compressed, LOCK_LARGEST_PLAIN);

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
  } catch {
    throw lockFailure();
  }
}

function rounded(w, h, r) {
  return `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}`
    + `H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
}

function shapeOf(part, w, h) {
  const cut = part.form === 'cut';
  switch (part.role) {
    case 'app':
      if (cut) return { path: `M12 0H${w - 12}L${w} 12V${h - 12}L${w - 12} ${h}H12L0 ${h - 12}V12Z` };
      return { path: rounded(w, h, 11) };
    case 'inside':
      if (cut) return { path: `M0 0H${w - 15}L${w} 15V${h}H0Z`, extra: `M${w - 15} 0V15H${w}` };
      return { path: rounded(w, h, 2.5) };
    case 'outside':
      return { path: `M12 0H${w}L${w - 12} ${h}H0Z` };
    case 'job':
      return { path: `M0 0H${w - 12}L${w} ${h / 2}L${w - 12} ${h}H0Z` };
    default: {
      const r = h < 70 ? 5 : 8;
      return {
        path: `M0 ${r}A${w / 2} ${r} 0 0 1 ${w} ${r}V${h - r}A${w / 2} ${r} 0 0 1 0 ${h - r}Z`,
        extra: `M0 ${r}A${w / 2} ${r} 0 0 0 ${w} ${r}`,
      };
    }
  }
}

function partIcon(part) {
  const key = part.form === 'cut' ? `${part.role}-cut` : part.role;
  const paths = {
    app: [rounded(14, 11, 3.2)],
    inside: [rounded(14, 11, 0.6)],
    'app-cut': ['M3 0H11L14 3V8L11 11H3L0 8V3Z'],
    'inside-cut': ['M0 0H10L14 4V11H0Z', 'M10 0V4H14'],
    outside: ['M4 0H14L10 11H0Z'],
    job: ['M0 0H9.5L14 5.5L9.5 11H0Z'],
  }[key] || ['M0 2.4A7 2.4 0 0 1 14 2.4V8.6A7 2.4 0 0 1 0 8.6Z', 'M0 2.4A7 2.4 0 0 0 14 2.4'];
  return iconOf('icon', paths);
}

const iconOf = (look, paths) => svgNode('svg', { class: look, width: 14, height: 11, ...UNSAID },
  paths.map((d, at) => svgNode('path', at ? { class: 'extra', d } : { d })));

const ROLE_SIGNS = {
  outside: ['outside service', ['M4.5 1.5H1V10H9.5V6.5', 'M6.5 1H10V4.5', 'M10 1L5 6']],
  job: ['job', ['M5.5 1A4.5 4.5 0 0 1 5.5 10A4.5 4.5 0 0 1 5.5 1Z', 'M5.5 3V5.5L7.5 7']],
  folder: [null, ['M0.5 1.5H4L5.5 3H10.5V9.5H0.5Z']],
};

const signOf = (part) => part.word !== 'file' && ROLE_SIGNS[part.role];

function kindNodes(part) {
  const word = span('kind', part.word);
  const sign = signOf(part);
  return sign ? [roleSign(part.role, sign[0]), word] : [word];
}

const kindAndOutputs = (part) => [kindNodes(part), outputWords(part).map((word) => span('chip', word))];

function roleSign(role, name) {
  const look = name ? { role: 'img', 'aria-label': name } : UNSAID;
  return svgNode('svg', { class: 'role-sign', width: 11, height: 11, ...look },
    [name && titleNode(name), ROLE_SIGNS[role][1].map((d) => svgNode('path', { d }))]);
}

function partName(part) {
  const sign = signOf(part);
  return `${part.word} ${part.label}${sign?.[0] ? `, ${sign[0]}` : ''}`;
}

const boxShape = ({ width, height }, r = 2.5) => pathNode('shape', rounded(width, height, r));

function arrowHead(arrow) {
  const { x, y, direction } = arrow;
  const back = `${/down|right/.test(direction) ? '-' : ''}7.5`;
  return `M${x} ${y}l${/down|up/.test(direction) ? `-4.2 ${back}h` : `${back} -4.2v`}8.4Z`;
}

function openNode(world, place, content, look, before) {
  const { path, line } = place;
  const isNew = (key) => world.nodes.get(key)?.sign === '?';
  const files = isFolder(path) ? [...world.paths].filter(([own, key]) => own.startsWith(path) && !world.nodes.get(key).folder) : [];
  const isAbsent = files.length > 0 ? files.every(([own, key]) => isNew(key) || world.links.notCommitted.has(own)) : isNew(world.paths.get(path));
  const href = (before || !isAbsent) && codeHref(world.links, place, before);
  const read = !before && !isFolder(path) && world.read && ((event) => world.read(path, line, event));
  if (!href) return read ? actionButton(look, content, read) : null;
  const node = codeLink(content, { href }, look);
  if (read) on(node, 'click', read);
  return node;
}

const placeText = ({ path, line }) => (line === null ? path : `${path}:${line}`);
function placeNode(world, place, before, text = breakable(placeText(place)), look = 'place link') {
  return openNode(world, place, text, look, before) || span('place', text);
}

function nameNode(world, path, text) {
  const [, own, end, line = null] = /^(.*?)(\/|:(\d+))?$/.exec(path);
  const key = world.paths.get(own);
  if (!key) return text || path;
  return end === '/' && world.parts.has(key) ? actionButton('place link', text || path, () => world.go(key))
    : placeNode(world, { path: end === '/' ? path : own, line }, false, text);
}

function docText(text) {
  const blocks = [];
  let lines = [];
  let fence = null;
  const close = () => {
    if (fence) blocks.push(element('pre', 'block', fence.join('\n')));
    else if (lines.length > 0) blocks.push(para('doc', withCode(lines.join(' '))));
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

function writtenLine({ by, at, commit, codeChanged }, links) {
  const words = [by && ` by ${by.replace(/^human:/, '').replace(/^(human)?$/, 'a person')}`, at && ` on ${at.slice(0, 10)}`].filter(Boolean);
  if (commit) {
    const short = commit.slice(0, 7);
    words.push(`${words.length > 0 ? ',' : ''} for commit `, links.now && commit.length === 40
      ? codeLink(short, { href: links.now.replace(/blob\/.*/, `commit/${commit}`), title: commit })
      : span(null, short, { title: commit }));
  }
  return para('age', [words.length > 0 && ['Written', words, '.'], codeChanged && ' The code changed after this text.']);
}

function ageWords(age) {
  if (!age) return null;
  if (age.state === 'not-committed') return 'Description changed, not committed.';
  if (age.state === 'not-read') return 'The age of the description was not ready for this page.';
  if (age.state !== 'committed') return 'The age of the description is not known.';
  const commit = `commit ${age.commit.slice(0, 7)}`;
  const count = age.after === 0 ? 'No commit changed' : plural(age.after, 'commit changed', 'commits changed');
  const when = age.oldest ? `on or before ${age.time.slice(0, 10)} (${commit}, the oldest commit in this clone)`
    : `on ${age.time.slice(0, 10)} (${commit})`;
  return `Description last changed ${when}. ${count} this part after that.`;
}

const VIEWS = ['structure', 'change', 'impact'];

function decodeValue(text) {
  const bytes = text.split(/(%[0-9A-Fa-f]{2})/).flatMap((piece, at) => (at % 2
    ? [parseInt(piece.slice(1), 16)] : [...new TextEncoder().encode(piece)]));
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(new Uint8Array(bytes));
  } catch {
    return null;
  }
}

function readText(text) {
  const found = {};
  for (const item of text === '' ? [] : text.split('&')) {
    const at = item.indexOf('=');
    const key = item.slice(0, at);
    if (at < 0 || !['view', 'open', 'sel', 'commit', 'follow'].includes(key) || key in found) continue;
    const value = decodeValue(item.slice(at + 1));
    found[key] = { value, shown: value === null ? item.slice(at + 1) : value };
  }
  return found;
}

function canonical(position, homeOpen) {
  const value = (name) => percent(name, /[A-Za-z0-9\-._~:/@]/);
  return [
    position.view !== 'structure' && `view=${position.view}`,
    position.open !== homeOpen && `open=${position.open === null ? '' : value(position.open)}`,
    position.sel !== null && `sel=${value(position.sel)}`,
    position.view === 'change' && position.commit && `commit=${value(position.commit)}`,
    position.follow && `follow=${value(position.follow)}`,
  ].filter(Boolean).join('&');
}

function resolvePosition(found, map) {
  const notices = [];
  const say = (what) => notices.push(`The position names a ${what}`);
  const home = { view: 'structure', open: map.homeOpen, sel: null };
  const absent = (item) => `The position names a part that is not on this map: ${item.shown}.`;
  let view = 'structure';
  if (found.view && VIEWS.includes(found.view.value)) view = found.view.value;
  else if (found.view) say(`view that does not exist: ${found.view.shown}.`);
  let open = map.homeOpen;
  let sel = null;
  const commit = map.hasCommits && view === 'change' && found.commit ? found.commit.value : null;
  const lost = (words) => ({ position: home, notices: [...notices, `${words} The page shows home.`] });
  if (found.follow) {
    const follow = found.follow.value === null ? null : map.routeOf(found.follow.value, found.open?.value);
    if (follow) return { position: { ...home, ...(commit && { view, commit }), ...follow }, notices };
    return lost(`This map cannot follow the address ${found.follow.shown}.`);
  }
  const name = found.open ? found.open.value : undefined;
  if (name === '') open = map.top;
  else if (name !== undefined && map.isRemoved(name)) {
    ({ open } = map.removedPlace(name));
    if (view === 'change') sel = map.removedPlace(name).box;
    else say(`part that was removed: ${name}. The page shows the place that contained it.`);
  } else if (name !== undefined && !map.isPart(name)) {
    return lost(absent(found.open));
  } else if (name !== undefined && !map.hasLevel(name)) {
    open = map.levelOf(name);
    sel = name;
  } else if (name !== undefined) open = name;
  const chosen = found.sel && (name === undefined || name === '' || (map.isPart(name) && map.hasLevel(name)))
    ? found.sel.value : undefined;
  if (chosen === null || (chosen !== undefined && !map.isPart(chosen) && !map.isRemoved(chosen))) {
    notices.push(absent(found.sel));
  } else if (chosen !== undefined) {
    if ((name === undefined || map.inFolder(open, chosen)) && !map.onLevel(open, chosen, view)) {
      open = map.isRemoved(chosen) ? map.removedPlace(chosen).open : map.levelOf(chosen);
    }
    if (map.onLevel(open, chosen, view)) sel = chosen;
    else say(`part that is not in this picture: ${chosen}.`);
  }
  return { position: { view, open, sel, commit }, notices };
}

let addressKey = '';

function addressText() {
  const href = window.location.href;
  if (!href.includes('#')) return null;
  const text = href.slice(href.indexOf('#') + 1);
  if (addressKey === '' || (text !== addressKey && !text.startsWith(`${addressKey}&`))) return text;
  return text.slice(addressKey.length + 1);
}

function addressOf(text) {
  if (addressKey === '') return text;
  return text === '' ? addressKey : `${addressKey}&${text}`;
}

const fullAddress = (text) => `${window.location.href.split('#')[0]}#${addressOf(text)}`;

function inFrame() {
  try {
    return window.self !== window.top;
  } catch {
    return true;
  }
}

function writeAddress(text, push) {
  const href = window.location.href;
  const write = (address) => window.history[push && !window.history.state?.read ? 'pushState' : 'replaceState'](null, '', address);
  if (addressOf(text) === '' && inFrame()) {
    if (href.includes('#')) write(href.split('#')[0]);
    return;
  }
  if (href.includes('#') && href.slice(href.indexOf('#') + 1) === addressOf(text)) return;
  write(fullAddress(text));
}

const MANIFESTS = { ruby: /(^|\/)(Gemfile|[^/]+\.gemspec)$/, js: /(^|\/)package\.json$/, go: /(^|\/)go\.mod$/, crate: /(^|\/)Cargo\.toml$/ };

function userReaders(parts, relations, shown) {
  const counts = new Map();
  for (const { from, to } of relations) {
    if (!shown.has(to)) continue;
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

const LABEL_CHAR = 8.4;

function labelLines(label, room) {
  const pieces = label.split(/(?<=[_\-/ ])|(?=\.[^.]*$)/);
  let one = pieces.shift();
  while (pieces.length > 0 && (one + pieces[0]).length * LABEL_CHAR <= room) one += pieces.shift();
  return [one, pieces.join('')].map((line) => span(null, line));
}

function levelText(part, ending, width, readers) {
  const wraps = part.label.length * LABEL_CHAR > width - 22;
  const [urls, most] = hasFact(part, 'urls')?.value.split(/, (.*)/s) || [];
  const words = urls ? most?.replace('of them ', '') : part.line || part.description?.summary;
  const facts = !isCode(part) || hasFacts(part);
  return [
    div('l1', kindAndOutputs(part)),
    div(wraps ? 'label wraps' : 'label', wraps ? labelLines(part.label, width - 22) : part.label),
    div(words || facts ? 'summary' : 'summary none',
      words ? withCode(words) : urls ? null : facts ? boxFacts(part, width, wraps ? 1 : 2, readers) : 'no description yet'),
    isCode(part) && div('l4', [
      span('badges', badgeWords(part).map((word) => span('badge', word))),
      urls && span('inside', [plural(Number(urls), 'URL'), span('sign', '›')]),
      ending,
    ]),
  ];
}

function boxFacts(part, width, lines, readers) {
  const room = width - (part.role === 'outside' ? 34 : 22);
  const words = packageWords(part, room, lines, readers);
  if (words) return words;
  const facts = storeFacts(part);
  if ((part.role === 'data' || hasFiles(part)) && facts.length > 0) {
    let [word, value] = facts[0];
    const [one, two, ...rest] = value.split(', ');
    if (hasFiles(part) && rest.length > 0) value = `${one}, ${two}, ${rest.reduce((sum, item) => sum + parseInt(item, 10), 0)}\u00a0other`;
    return [(word.length + value.length + 2) * 6.6 > room * lines ? '' : `${word} `, coded(value)];
  }
  return facts.flatMap(([word, value], index) => [index > 0 ? ' · ' : '', `${word} `, coded(value)]);
}

function outsideText(part) {
  return [
    div('l1', kindNodes(part)),
    div('l2', [
      span('label', part.label),
      span('chip outside-word', 'outside'),
    ]),
    part.line && div('fact-line', part.line),
  ];
}

const insideButton = ({ insideCount: count, open }) => count > 0 && markButton(`${count} inside`, open, 'Open: show the parts inside');

function markButton(text, act, title) {
  const button = actionButton('inside', [text, span('sign', '›')], (event) => {
    event.stopPropagation();
    act();
  }, { tabindex: -1, title });
  on(button, 'dblclick', (event) => event.stopPropagation());
  return button;
}

function boxAttributes(place, cls, label, name) {
  return {
    class: cls, transform: `translate(${place.x} ${place.y})`, role: 'button', tabindex: 0,
    'aria-pressed': 'false', 'aria-label': label, 'data-label': label, 'data-part': name,
  };
}

function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const { path, extra } = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  const label = partName(part);
  const ending = insideButton(look);
  return svgNode('g', boxAttributes(place, classes.join(' '), label, part.name), [
    pathNode('shape', path),
    extra && pathNode('shape-extra', extra),
    placedText(place, '', look.outside ? outsideText(part) : levelText(part, ending, w, look.readers)),
    titleNode(label),
  ]);
}

const insideCounts = (counts) => SUMMARY.slice(0, 3).filter((key) => counts[key] > 0).map((key) => [countNode(counts, key, ''), ' · ']);

function folderGroup(place, part, look) {
  const { width: w } = place;
  const label = `folder ${part.label}, ${look.insideCount} inside`;
  return svgNode('g', boxAttributes(place, 'box folder', label, part.name), [
    boxShape(place),
    pathNode('shape-extra', `M0 10H${0.36 * w}L${0.36 * w + 10} 0`),
    placedText(place, '', [
      div('l1', kindNodes(part)),
      div('label', part.label),
      div('summary', [look.counts && insideCounts(look.counts), look.items]),
      div('l4', [span('badges'), insideButton(look)]),
    ]),
    titleNode(`folder ${part.label}`),
  ]);
}

const ROW_HEIGHT = 24;
const QUIET_HEIGHT = 42;

function pathIcon(folder) {
  const paths = folder ? ['M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z', 'M0.5 4H13.5'] : ['M2.5 0.5H8L11.5 4V10.5H2.5Z'];
  return iconOf('icon folder-icon', paths);
}

function pathName(name, cls, isFrame) {
  const folder = name.endsWith('/');
  return [pathIcon(folder || isFrame), span(cls, folder ? [name.slice(0, -1), span('slash', '/')] : name, cls === 'label' ? null : { title: name })];
}

function itemGroup(place, part, look) {
  const frame = place.look === 'frame';
  const quiet = place.height === QUIET_HEIGHT;
  const label = partName(part);
  const head = [/^[jo]/.test(part.role) ? [kindNodes(part).slice(0, part.role === 'job' || 2), span('label', part.label)] : pathName(place.name, 'label', frame).slice(!quiet && part.role === 'app'), frame && look.outside && span('chip', 'outside')];
  const end = frame && !place.text ? insideButton(look)
    : place.text && span(`item-text${place.text[0] === '/' ? ' address' : ''}`, withCode(place.text));
  return svgNode('g', boxAttributes(place, `box item ${frame ? 'open-folder' : 'small'}${quiet ? ' quiet-box' : ''}`, label, part.name), [
    boxShape(place, frame ? 8 : 2.5),
    placedText({ width: place.width, height: frame ? 40 : place.height }, '',
      frame || quiet ? [head, end] : [div('item-line', [span('item-head', head), end]), place.aside && div('says', place.aside)]),
    titleNode(place.more ? `${label}: ${place.more}` : label),
  ]);
}

const quietGroup = (place, part, node) => itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: place.inside || node.why, more: node.why }, part, {});

function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y, inside]) => ({ part: model.nodes.get(model.paths.get(path)).key, x, y, width, inside }));
}

function needsAll({ boxes, full }, sel, inImpact) {
  const shown = new Set(boxes.map((place) => place.part));
  const hidden = new Set(full.boxes.map((place) => place.part).filter((name) => !shown.has(name)));
  return hidden.has(sel) || (inImpact && full.lines.some(({ from, to }) => (from === sel && hidden.has(to)) || (to === sel && hidden.has(from))));
}

function makePictures(levels) {
  const all = new Map(levels.map((level) => [level.open ?? '', level]));
  let unfolded;
  return {
    has: (open) => all.has(open),
    of(open, view, sel = null) {
      const level = all.get(open ?? '');
      const own = level?.full && (unfolded === open || needsAll(level, sel, view === 'impact')) ? level.full : level;
      return (view === 'change' && own?.change) || own;
    },
    opensAll(open, folder) {
      const { full } = all.get(open ?? '');
      return full && !(full.rows || []).some((row) => row.more && row.part === folder);
    },
    showAll: (open) => { unfolded = open; },
  };
}

function rowNode(row, open, holder) {
  const content = row.more ? actionButton('more-row', row.text, () => open(row.part))
    : div('frame-row', [pathName(row.text, 'row-name'), row.note && span('item-text', row.note)], { 'data-path': `${pathOf(holder)}/${row.text}` });
  return svgNode('foreignObject', { x: row.x, y: row.y, width: row.width, height: ROW_HEIGHT }, content);
}

const wordNode = (word) => svgNode('text', { class: 'line-word', x: word.x, y: word.y }, word.text);

const requestLines = ({ request }) => (request?.path ? [request, ...(request.others || [])] : []);

function requestNode({ part, path, arrow, arrows = [arrow], word }) {
  return svgNode('g', { class: arrow ? 'request' : 'request shared', ...(part && { 'data-part': part }) }, [
    pathNode('path', path),
    arrows.map((own) => pathNode('head', arrowHead(own))),
    wordNode(word),
  ]);
}

function folderPart(name, label, parent, path, more) {
  return [name, {
    name, role: 'folder', word: label.endsWith('/') ? 'folder' : 'file', label, parent, ...more,
    facts: [], outputs: [], tags: [], entryPoints: [], pages: [], code: { path, line: null },
  }];
}

function nameFrames(folders, levels, { nodes, paths }) {
  let open;
  const boxes = new Set(folders.map((folder) => folder.name));
  const named = (name) => (name === 'dir:.' ? open : name.startsWith('file:') ? `/${name.slice(5)}`
    : name.startsWith('dir:') && !boxes.has(name) ? nodes.get(paths.get(name.slice(4)))?.key ?? name : name);
  for (const level of levels) {
    open = level.open;
    const own = new Set(picturesOf(level).flatMap((places) => places.boxes).map((place) => place.part));
    const apart = (name) => (own.has(named(name)) ? name : named(name));
    for (const places of picturesOf(level)) {
      for (const place of places.boxes) Object.assign(place, { walk: apart(place.part), part: named(place.part) });
      for (const row of places.rows || []) row.part = named(row.part);
      for (const line of places.lines) Object.assign(line, { walk: { from: apart(line.from), to: apart(line.to) }, from: named(line.from), to: named(line.to) });
    }
  }
}

function flowBox(place, part, look) {
  const lines = (place.text || '').split('\n');
  const label = partName(part);
  return svgNode('g', boxAttributes(place, 'box station flow', label, part.name), [
    boxShape(place),
    placedText(place, '', [
      div('l1', [span('kind', place.kind),
        place.aside ? span('aside-word', place.aside) : insideButton(look)]),
      div('label', pathName(place.name, 'label').slice(1)),
      lines.map((line, at) => div('fact-line', at === 0 && look.routes ? markButton(line, look.routes, 'Show all routes') : line)),
    ]),
    titleNode(label),
  ]);
}

function quietParts(levels, model) {
  const rowOf = ({ part, name }) => model.nodes.get(part) || (part[0] === '/' && { label: name, why: '', title: '', sign: '', children: [], keys: [part] });
  return levels.flatMap((level) => picturesOf(level)
    .flatMap((places) => [...quietPlaces(places, model), ...places.boxes.filter(({ look, part }) => look === 'frame' || /^(dir:|\/)/.test(part))])
    .map((place) => [/level$/.test(place.band), place.part, level.open, rowOf(place)]))
    .filter(([, , , row]) => row && !row.part)
    .sort(([a], [b]) => b - a)
    .map(([, part, open, row]) => folderPart(part, row.label, open, part[0] === '/' ? part.slice(1) : `${part.slice(4)}/`, { quiet: row }));
}

function readRest(data, model, all) {
  try {
    const others = data.levels.filter((level) => level !== firstLevel(data));
    readLevels(data, others);
    nameFrames(data.folders, others, model);
    for (const [name, part] of quietParts(data.levels, model)) for (const map of all) if (!map.get(name)?.folder) map.set(name, part);
  } catch {
    showUnread();
  }
}

const FULL_LINES = 40;

const lineKey = (from, to) => `${from}\n${to}`;

const directOf = ({ direct }, relations) => (direct === null ? null : relations[direct]);

const isIn = (parts, name, holder) => name === holder || (parts.has(name) && isIn(parts, parts.get(name).parent, holder));

const isWithin = (parts, a, b) => isIn(parts, a.from, b.from) && isIn(parts, a.to, b.to);

const folderReads = (line, parts, relations) => relations.flatMap((item) => item.found.filter((found) => found.fact === 'reads-folder' && isWithin(parts, item, line)));

function lineGroup(place, parts, relations) {
  const [from, to] = [place.from, place.to].map((name) => parts.get(name)?.label ?? name);
  let title = `${from} uses ${to}`;
  if (place.removed) {
    title += ' — removed';
  } else {
    title += ` — ${place.exact ? 'exact' : 'approximate'}`;
    const how = foundWords(place, directOf(place, relations), folderReads(place, parts, relations)).split('`').join('');
    if (how) title += `, ${how}`;
  }
  return svgNode('g', {
    class: `line${place.exact ? '' : ' approximate'}${place.quiet ? ' quiet-line' : ''}`,
    'data-from': place.from,
    'data-to': place.to,
  }, [
    titleNode(title),
    pathNode('hit', place.path),
    pathNode('path', place.path),
    pathNode('head', arrowHead(place.arrow)),
  ]);
}

const insideBoxes = (level) => level.boxes.filter((place) => !place.band.endsWith('level') && !(place.look === 'frame' && (level.flow || !level.request)));

function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all || inner.request) return inner.facts.parts;
  return insideBoxes(inner).length;
}

function onlyFolder(name, levels, parts) {
  const inner = levels.get(name);
  const inside = inner ? insideBoxes(inner) : [];
  const part = inside.length === 1 ? parts.get(inside[0].part) : null;
  return part?.word === 'folder' && levels.has(part.name) ? part.name : null;
}

function placedText(place, cls, content) {
  const text = div(`text ${cls}`, content);
  text.style.width = `${place.width}px`;
  text.style.height = `${place.height}px`;
  return svgNode('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }, text);
}

const PATH_HEIGHT = 34;

function pathLabel(item, parts, repository) {
  if (item.name === null) return repository;
  const part = parts.get(item.name);
  return item.name.endsWith(':.') && part.label === repository ? `${part.word} ${part.label}` : part.label;
}

function pathGroup(places, open, go, texts) {
  const { frame, head } = places;
  const at = head.text.lastIndexOf(' · ');
  const nodes = [
    svgNode('rect', { class: 'frame', rx: 14, ...frame }),
    pathNode('contains', places.contains || ''),
    svgNode('g', { class: 'frame-head', 'data-at': `${head.x} ${head.y} ${(frame ? frame.x + frame.width : places.width) - head.width}`, transform: `translate(${head.x} ${head.y})` },
      placedText(head, '', [head.text.slice(0, at), span('quiet', head.text.slice(at))])),
  ];
  places.path.forEach((item, index) => {
    const last = index === places.path.length - 1;
    const next = places.path[index + 1];
    const middle = item.y + PATH_HEIGHT / 2;
    const text = texts[index];
    if (next) nodes.push(pathNode('contains', `M${item.x + item.width} ${middle}H${next.x}`));
    let attributes = { class: 'path-box', transform: `translate(${item.x} ${item.y})` };
    if (last && open !== null) attributes = boxAttributes(item, 'box open-part path-box', text, open);
    else if (!last) attributes = { ...attributes, class: 'path-box crumb', ...UNSAID };
    const group = svgNode('g', attributes, [
      svgNode('rect', { class: 'shape', width: item.width, height: PATH_HEIGHT, rx: 2.5 }),
      placedText({ ...item, height: PATH_HEIGHT }, '', div('l1', span('label', text))),
      titleNode(text),
    ]);
    if (!last) on(group, 'click', () => go(item.name));
    nodes.push(group);
  });
  return svgNode('g', { class: 'path-row' }, nodes);
}

function drawLevel(svg, view, entering) {
  const { level: places, parts, levels, relations } = view;
  const all = view.view === 'change';
  const lines = svgNode('g', { class: 'lines' });
  const routed = places.lines.filter((place) => place.path);
  const draw = (quiet) => {
    for (const place of routed) if (Boolean(place.quiet) === quiet) lines.append(lineGroup(place, parts, relations));
  };
  draw(false);
  svg.drawHidden = () => {
    draw(true);
    svg.drawHidden = null;
  };
  if (view.view !== 'structure') svg.drawHidden();
  const shown = [...places.boxes].sort((a, b) => a.y - b.y || a.x - b.x);
  const boxes = svgNode('g', { class: 'boxes' });
  const frames = svgNode('g', { class: 'frames' });
  const readers = userReaders(parts, relations, new Set(shown.map((place) => place.part)));
  for (const place of shown) {
    const part = parts.get(place.part);
    if (!part) continue;
    const look = {
      outside: place.band.endsWith('level'),
      insideCount: place.part === places.open ? 0 : insideOf(levels.get(place.part), all),
      open: () => view.open(place.part),
      readers: readers.get(place.part),
      routes: place.kind === 'routes' && view.routes,
    };
    if (place.look && place.look !== 'large') {
      (place.look === 'frame' ? frames : boxes).append(itemGroup(place, part, look));
      continue;
    }
    const group = place.kind ? flowBox(place, part, look) : part.folder ? folderGroup(place, part, {
      ...look,
      items: part.folder.items.map((name) => parts.get(name).label).join(', '),
      counts: all && view.counts.get(part.name),
    }) : boxGroup(place, { ...part, label: place.name || part.label, line: place.text }, look);
    boxes.append(group);
  }
  for (const { text, ...own } of places.groups || []) frames.append(svgNode('rect', { class: 'frame', rx: 8, ...own }), wordNode({ text, x: own.x + 12, y: own.y + 23 }));
  for (const place of quietPlaces(places, view.model)) boxes.append(quietGroup(place, parts.get(place.part), view.model.nodes.get(place.part)));
  const words = svgNode('g', { class: 'words' }, [
    requestLines(places).map(requestNode),
    places.flow && [places.flow.shared.map(requestNode), places.flow.captions.map(wordNode)],
    places.lines.filter((line) => line.word && !line.quiet).map((line) => filled(wordNode(line.word), { 'data-from': line.from, 'data-to': line.to })),
    (places.rows || []).map((row) => {
      const node = rowNode(row, view.unfold, parts.get(row.part));
      if (row.more) node.firstChild.dataset.part = row.part;
      return node;
    }),
  ]);
  const path = pathGroup(places, places.open, view.go, view.texts);
  if (entering) {
    flag(lines, 'entering');
    flag(boxes, 'entering');
  }
  const full = routed.length > FULL_LINES;
  const isRequest = places.request || places.flow;
  put(svg, 'class', `map view-${view.view}${places.request ? ' has-request' : ''}${places.flow ? ' has-flow' : ''}${places.frame ? '' : ' has-apps'}${full ? (isRequest ? ' many-pairs' : ' many-lines') : ''}`);
  svg.replaceChildren(path, frames, lines, words, boxes);
}

const boxesOf = (svg, name) => nodes(svg, '.box').filter((box) => box.dataset.part === name);

function linesOf(svg, name) {
  svg.drawHidden?.();
  return nodes(svg, '.line')
    .filter((line) => line.dataset.from === name || line.dataset.to === name);
}

function raiseLines(lines) {
  for (const line of lines) line.parentNode.append(line);
}

function markOnePart(svg) {
  flag(svg, 'one-part', pick(svg, '.line.lit, .line.chosen') !== null);
}

function lightPart(svg, name, on, impact) {
  for (const node of nodes(svg, '.box.lit, .line.lit')) flag(node, 'lit', false);
  const kept = on ? null : pick(svg, '.box:focus-visible');
  const part = kept ? kept.dataset.part : on && name;
  const way = part && impact?.boxes.has(part) ? wayTo(impact, part) : null;
  flag(svg, 'shows-way', way !== null);
  if (part) {
    for (const box of nodes(svg, '.box')) if (way ? way.boxes.has(box.dataset.part) : box.dataset.part === part) flag(box, 'lit');
    const lines = way ? nodes(svg, '.line').filter((line) => way.lines.has(keyOf(line))) : linesOf(svg, part);
    for (const line of lines) flag(line, 'lit');
    raiseLines(lines);
  }
  markOnePart(svg);
}

function showSelection(svg, name, lines) {
  for (const box of nodes(svg, '.box')) {
    const chosen = box.dataset.part === name;
    flag(box, 'selected', chosen);
    put(box, 'aria-pressed', chosen);
  }
  const chosen = name === null || !lines ? [] : linesOf(svg, name);
  for (const line of nodes(svg, '.line')) flag(line, 'chosen', chosen.includes(line));
  raiseLines(chosen);
  markOnePart(svg);
}

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'stale', 'by-rows'];

function clearMarks(svg) {
  svg.classList.remove('has-focus', 'many-marks', 'shows-way', 'shows-commit');
  for (const node of nodes(svg, '.box, .line, .frame, .line-word')) node.classList.remove(...MARK_CLASSES);
  for (const node of nodes(svg, '.mark-word, .stale-word, .line > .sign, .route-count')) node.remove();
  for (const box of nodes(svg, '.box')) {
    flag(box, 'counted', false);
    sayBox(box, '');
  }
}

function sayBox(box, words) {
  put(box, 'aria-label', box.dataset.label + words);
  const title = pick(box, ':scope > title');
  if (title) title.textContent = box.dataset.label + words;
}

function countBox(box, words) {
  const node = span('route-count', words);
  const short = words.includes(' of ') ? plural(parseInt(words, 10), 'route', 'routes') : words;
  const [small, badges] = ['.item-line', '.badges'].map((cls) => pick(box, cls));
  if (small) small.append(node);
  else if (badges) {
    badges.prepend(node);
    if (node.offsetWidth > badges.clientWidth) node.textContent = short;
  }
  else {
    const mark = pick(box, '.mark-word');
    if (mark) mark.after(node);
    else pick(box, '.l1').prepend(node);
  }
  flag(box, 'counted');
  const line = node.closest('.flow .l1');
  if (line && line.scrollWidth > line.clientWidth) node.textContent = short;
  sayBox(box, `${box.getAttribute('aria-label').slice(box.dataset.label.length)}, ${words}`);
}

function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  const path = box.matches('.path-box');
  const word = span('mark-word', path || mark.quiet || box.matches('.item:not(.quiet-box), .station') ? mark.word[0] : mark.word, { 'data-word': mark.word });
  const item = box.matches('.item');
  if (item) pick(box, '.label').after(word);
  else pick(box, '.l1').prepend(word);
  if (path) pick(box.ownerSVGElement, '.frame').classList.add('marked', ...mark.classes);
  if (mark.stale) {
    flag(box, 'stale');
    (item ? word : pick(box, '.flow div.label, .summary') || pick(box, '.text').lastChild).after(span('stale-word', NOT_UPDATED));
  }
  sayBox(box, `, ${mark.word}${mark.way ? `: ${mark.way}` : ''}${mark.stale ? `, ${NOT_UPDATED}` : ''}`);
}

function signPoint(path, frame) {
  const length = path.getTotalLength();
  const near = (point) => frame !== null
    && point.x > frame.x - 12 && point.x < frame.x + frame.width + 12
    && (Math.abs(point.y - frame.y) < 12 || Math.abs(point.y - frame.y - frame.height) < 12);
  const at = (part) => path.getPointAtLength(length * part);
  return at([0.5, 0.4, 0.6, 0.3, 0.7].find((part) => !near(at(part))) ?? 0.5);
}

function addSign(line, text, frame) {
  const point = signPoint(pick(line, '.path'), frame);
  line.append(svgNode('g', { class: 'sign', ...UNSAID }, [
    svgNode('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgNode('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

function isShownByRows({ dataset: own }, lines, parts, relations) {
  const inner = lines.map((line) => line.dataset).filter((line) => line !== own && isWithin(parts, line, own));
  return inner.length > 0 && relations.every((item) => !isWithin(parts, item, own) || inner.some((line) => isWithin(parts, item, line)));
}

function paintChange(svg, marks, frame, parts, relations) {
  clearMarks(svg);
  for (const box of nodes(svg, '.box')) {
    const mark = box.matches('.open-part') ? marks.open : marks.boxes.get(box.dataset.part);
    if (mark) markBox(box, { ...mark, classes: [mark.cls] });
  }
  const marked = [];
  for (const line of nodes(svg, '.line')) {
    const change = marks.lines.get(keyOf(line));
    if (change !== 'new' && change !== 'removed') continue;
    line.classList.add('marked', `m-${change}`);
    addSign(line, change === 'new' ? '+' : '−', frame);
    marked.push(line);
  }
  const twice = marked.filter((line) => line.matches('.quiet-line.m-new') && isShownByRows(line, marked, parts, relations));
  for (const line of twice) flag(line, 'by-rows');
  flag(svg, 'many-marks', marked.length - twice.length > FULL_LINES);
  raiseLines(marked);
}

function paintImpact(svg, impact) {
  clearMarks(svg);
  if (impact === null) return;
  flag(svg, 'has-focus');
  const classes = (mark) => [mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect'];
  for (const box of nodes(svg, '.box:not(.open-part)')) {
    const name = box.dataset.part;
    const mark = impact.boxes.get(impact.folder?.part === name && box.matches('.open-folder') ? impact.folder.walk : name);
    if (mark) {
      markBox(box, {
        classes: classes(mark),
        word: impactWord(mark),
        quiet: !mark.direct,
        way: !mark.direct && wayTo(impact, name).names.map(impact.nameOf).join(' → '),
      });
    } else if (!impact.inside(name)) {
      flag(box, 'dim');
    }
  }
  for (const line of nodes(svg, '.line')) {
    const mark = impact.lines.get(keyOf(line));
    if (mark) line.classList.add('marked', ...classes(mark));
  }
  for (const word of nodes(svg, '.line-word[data-to]')) flag(word, 'dim', !impact.lines.has(keyOf(word)));
  raiseLines(nodes(svg, '.line.indirect'));
  const direct = nodes(svg, '.line.direct');
  flag(svg, 'many-marks', impact.seeds.size > 1 && direct.length > FULL_LINES);
  raiseLines(direct);
}

function changeSummary(data, levelChange) {
  const text = comparedWords(data.compared, data.uncommitted);
  const words = span('compared', levelChange ? text.replace(/^C/, 'Boxes in this picture, c') : text);
  words.title = dotted([data.compared.commit, data.compared.time]);
  if (!levelChange) return span('summary-line', words);
  const counts = span('tallies', SUMMARY.map((key) => countNode(levelChange.counts, key, levelChange.counts[key] ? 'tally ' : 'tally zero ')));
  return span('summary-line', [counts, words]);
}

function impactLine(label, { usedBy, uses, inside, boxes, folder }, routes) {
  const sign = (cls, text) => span(`impact-sign ${cls}`, text, UNSAID);
  const name = strong(label);
  const [users, needs] = [usedBy, uses].map((walk) => {
    const depths = [...walk].filter(([name]) => boxes.has(name) && !inside(name)).map(([, depth]) => depth);
    const direct = depths.filter((depth) => depth === 1).length;
    return { direct, more: depths.length - direct };
  });
  return span('impact-line', [
    users.direct && !(routes && boxes.has(folder?.walk)) ? [sign('i-usedby', '▲'), ' If you change ', name, `, ${plural(users.direct, 'part that uses it', 'parts that use it')} may break${users.more ? `, and ${users.more} more through them` : ''}.`]
      : routes ? [sign('i-usedby', '▲'), ` ${routes.replace(/approximate$/, '$& routes')} can use a file of `, name, '.'] : ['Nothing in this picture uses ', name, '.'],
    needs.direct ? [' ', sign('i-uses', '▼'), ` It uses ${plural(needs.direct, 'part')}.`] : ' It uses no other part in this picture.',
  ]);
}

const MOTION_MS = 200;
const SAMPLES = 40;
let motionRun = 0;

const numbersOf = (text) => ((text || '').match(/-?[\d.]+(?:e[-+]?\d+)?/g) || []).map(Number);
const between = (a, b, t) => a + (b - a) * t;
const keyOf = (line) => lineKey(line.dataset.from, line.dataset.to);
function fade(node, p, opacity) {
  if (p < 1) node.style.opacity = opacity;
  else node.removeAttribute('style');
}

function samplesOf(path, d) {
  put(path, 'd', d);
  const length = path.getTotalLength();
  return Array.from({ length: SAMPLES + 1 }, (_, i) => path.getPointAtLength(length * i / SAMPLES));
}

function motionBefore(svg) {
  motionRun += 1;
  const boxes = new Map(nodes(svg, '.boxes > .box').map((box) => [box.dataset.part, box.getAttribute('transform')]));
  const lines = new Map();
  for (const line of nodes(svg, '.lines > .line')) lines.set(keyOf(line), { d: pick(line, '.path').getAttribute('d'), head: pick(line, '.head').getAttribute('d') });
  const frame = pick(svg, '.frame');
  return { boxes, lines, frame: frame?.getAttribute('height'), view: svg.getAttribute('viewBox') };
}

function motionSteps(svg, before) {
  const steps = [];
  const comeIn = (nodes) => steps.push((p) => {
    for (const node of nodes) fade(node, p, Math.max(0, 2 * p - 1));
  });
  for (const box of nodes(svg, '.boxes > .box')) {
    const old = before.boxes.get(box.dataset.part);
    const now = box.getAttribute('transform');
    if (old === undefined) comeIn([box]);
    else if (old !== now) {
      const [ax, ay] = numbersOf(old);
      const [bx, by] = numbersOf(now);
      steps.push((p, e) => put(box, 'transform', p < 1 ? `translate(${between(ax, bx, e)} ${between(ay, by, e)})` : now));
    }
  }
  for (const line of nodes(svg, '.lines > .line')) {
    const old = before.lines.get(keyOf(line));
    const path = pick(line, '.path');
    const d = path.getAttribute('d');
    if (old === undefined) comeIn(nodes(line, '.path, .head, .sign'));
    else if (old.d !== d) {
      const from = samplesOf(path, old.d);
      const points = samplesOf(path, d);
      const head = pick(line, '.head');
      const [ax, ay] = numbersOf(old.head);
      const [bx, by] = numbersOf(head.getAttribute('d'));
      const signs = nodes(line, '.sign');
      steps.push((p, e) => {
        put(path, 'd', p < 1 ? `M${points.map((b, i) => `${between(from[i].x, b.x, e)} ${between(from[i].y, b.y, e)}`).join('L')}` : d);
        if (p < 1) put(head, 'transform', `translate(${(ax - bx) * (1 - e)} ${(ay - by) * (1 - e)})`);
        else head.removeAttribute('transform');
        for (const node of signs) fade(node, p, p * p);
      });
    }
  }
  const frame = pick(svg, '.frame');
  const height = frame?.getAttribute('height');
  if (frame && before.frame && before.frame !== height) steps.push((p, e) => put(frame, 'height', p < 1 ? between(+before.frame, +height, e) : height));
  const view = svg.getAttribute('viewBox');
  if (before.view && before.view !== view) {
    const a = numbersOf(before.view);
    const b = numbersOf(view);
    let set = null;
    steps.push((p, e) => {
      if (set !== null && svg.getAttribute('viewBox') !== set) return;
      set = p < 1 ? a.map((n, i) => between(n, b[i], e)).join(' ') : view;
      put(svg, 'viewBox', set);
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

const SMALLEST = 0.25;
const LARGEST = 3;
const LARGEST_FIT = 1.5;
const READABLE = 0.5;
const CLEAR = 0.75;

function placeDots(stage, x, y, k) {
  let step = 20 * k;
  while (step < 12) step *= 2;
  while (step > 48) step /= 2;
  stage.style.backgroundSize = `${step}px ${step}px`;
  stage.style.backgroundPosition = `${(-x * k) % step}px ${(-y * k) % step}px`;
}

const factsHeight = (stage) => pick(stage, '.facts')?.offsetHeight ?? 0;

function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0, start: 0 };
  let top = 0;
  let fitted = false;
  let automatic = false;
  let fitRoom = 0;
  let way = null;
  let beside = false;

  const size = () => ({ cw: stage.clientWidth, ch: stage.clientHeight });

  function apply() {
    const { cw, ch } = size();
    if (cw === 0 || ch === 0) return;
    top = rectOf(stage).top;
    put(svg, 'viewBox', `${camera.x} ${camera.y} ${cw / camera.k} ${ch / camera.k}`);
    placeDots(stage, camera.x, camera.y, camera.k);
    percent.textContent = `${Math.round(camera.k * 100)}%`;
    const head = pick(svg, '.frame-head');
    if (head) {
      const [x, y, end] = head.dataset.at.split(' ');
      put(head, 'transform', `translate(${Math.max(x, Math.min(camera.x + 8 / camera.k, end))} ${y})`);
    }
  }

  function fit(after) {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height - camera.start;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    const ah = ch - factsHeight(stage) - 8;
    fitRoom = room();
    const scale = (width, height) => Math.max(Math.min((width - 16) / W, height / H, LARGEST_FIT), 0.01);
    if (way) fitWay(Math.min(cw - fitRoom, window.innerWidth), Math.min(ah, way.height()), scale);
    else if (!camera.place?.(cw, ah)) {
      const k = scale(beside ? cw - fitRoom : cw, ah);
      camera.k = k;
      camera.x = (W - Math.max(cw - fitRoom, W * k + 16) / k) / 2;
      camera.y = camera.start - Math.max(0, ah / k - H) * 0.35;
    }
    fitted = true;
    apply();
    if (after) after();
    automatic = true;
  }

  function fitWay(width, height, scale) {
    apply();
    const s = rectOf(stage);
    const [boxes, all] = [way.boxes, [...way.boxes, ...way.lines]].map((nodes) => nodes.map((node) => {
      const r = rectOf(pick(node, '.shape, .path') || node);
      return [[(r.left - s.left) / camera.k + camera.x, r.width / camera.k], [(r.top - s.top) / camera.k + camera.y, r.height / camera.k]];
    }));
    const sides = [[width, camera.width, 0.5], [height, camera.height, 0.35]].map(([room, whole, part], at) => {
      const own = boxes.map((box) => box[at]).sort((a, b) => a[0] - b[0]);
      const first = Math.min(...all.map((item) => item[at][0]));
      return { room: room - 24, whole, part, own, first, length: Math.max(...all.map(({ [at]: [from, size] }) => from + size)) - first };
    });
    const k = Math.max(window.innerWidth > 760 ? READABLE : 0, Math.min(Math.max(scale(stage.clientWidth, height), CLEAR), ...sides.map(({ room, length }) => room / length)));
    camera.k = k;
    [camera.x, camera.y] = sides.map(({ room, whole, part, own, first, length }) => {
      if (whole * k <= room) return (whole - (room + 24) / k) * part;
      if (length * k <= room + 1) return Math.min(first, Math.max(0, first + length - room / k)) - 12 / k;
      const shown = ([at]) => own.filter(([from, size]) => from >= at && (from + size - at) * k <= room).length;
      return own.reduce((best, box) => (shown(box) > shown(best) ? box : best))[0] - 12 / k;
    });
  }

  function follow() {
    if (!fitted) return fit();
    const now = rectOf(stage).top;
    camera.y += (now - top) / camera.k;
    apply();
  }

  function scaleAt(factor, px, py) {
    const k = Math.min(LARGEST, Math.max(Math.min(SMALLEST, camera.k), camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    automatic = false;
    apply();
  }

  function shift(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  function moveBy(dx, dy) {
    automatic = false;
    shift(dx, dy);
  }

  const scaleAtCentre = (factor) => scaleAt(factor, stage.clientWidth / 2, stage.clientHeight / 2);

  const framed = inFrame();
  let active = !framed;
  const activate = (on) => {
    if (!framed) return;
    active = on;
    flag(stage, 'active', on);
  };
  on(document, 'pointerdown', (event) => {
    const inside = stage.contains(event.target);
    if (!(inside && event.pointerType === 'touch')) activate(inside);
  }, true);
  on(window, 'blur', () => activate(false));

  on(stage, 'wheel', (event) => {
    if (!active || event.target.closest('.card, .legend')) return;
    event.preventDefault();
    const box = rectOf(stage);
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
    roomChanged: () => automatic && fitRoom !== room(),
    keepRoom: () => { fitRoom = room(); },
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAt,
    scaleAtCentre,
    view: camera,
    setWay: (next) => { way = next; },
    setBeside: (on) => { beside = on; },
    moveBy,
    shift,
    setPicture(width, height, start) {
      camera.start = start;
      camera.width = width;
      camera.height = height;
      if (fitted) apply();
    },
  };
}

function revealBox(stage, box, camera, card) {
  const s = rectOf(stage);
  const r = rectOf(pick(box, '.shape'));
  const bottom = Math.min(s.bottom - factsHeight(stage), s.top + card.height());
  const by = (low, high, start, end) => {
    if (low >= start && high <= end) return 0;
    return low < start || high - low > end - start - 32 ? start + 16 - low : end - 16 - high;
  };
  const dx = by(r.left, r.right, s.left, s.right - card.room());
  const dy = by(r.top, r.bottom, s.top, bottom);
  if (dx !== 0 || dy !== 0) camera.shift(dx, dy);
}

function bareHome(svg, { path, frame, width, height }) {
  const alone = pick(document, '.bare-map') && path.length === 1 && frame;
  flag(svg, 'no-path', !!alone);
  return alone ? [width, height - 10, frame.y - 14] : [width, height, 0];
}

const PRESSED = '.box, .crumb, .more-row';

function followDrag(svg, camera, onClick) {
  const framed = inFrame();
  let press = null;
  on(svg, 'pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest(PRESSED)) return;
    const still = framed && event.pointerType === 'touch';
    const { clientX: x, clientY: y } = event;
    press = { x, y, lastX: x, lastY: y, moved: false, still };
    if (still) return;
    try {
      svg.setPointerCapture(event.pointerId);
    } catch {
    }
  });
  on(svg, 'pointermove', (event) => {
    if (!press || press.still) return;
    if (!press.moved && Math.hypot(event.clientX - press.x, event.clientY - press.y) >= 3) {
      press.moved = true;
      flag(svg, 'moving');
    }
    if (press.moved) camera.moveBy(event.clientX - press.lastX, event.clientY - press.lastY);
    press.lastX = event.clientX;
    press.lastY = event.clientY;
  });
  const end = (event, click) => {
    if (!press) return;
    if (click && !press.moved) onClick();
    press = null;
    flag(svg, 'moving', false);
    if (svg.hasPointerCapture(event.pointerId)) svg.releasePointerCapture(event.pointerId);
  };
  on(svg, 'pointerup', (event) => end(event, true));
  on(svg, 'pointercancel', (event) => end(event, false));
}

function showFacts(node, level, buttons, notRead, parts) {
  const { facts, flow } = level;
  const folders = level.parts.filter((name) => hasFiles(parts.get(name))).length;
  const items = [...(flow ? [flow.summary] : [
    plural(facts.parts, 'part'),
    plural(facts.relations, 'relation'),
    facts.outside > 0 && plural(facts.outside, 'related part outside', 'related parts outside'),
    facts.noDescription > 0 && `${facts.noDescription} of ${plural(facts.parts - folders, 'part')} ${facts.noDescription === 1 ? 'has' : 'have'} no description`,
  ]),
    notRead.length > 0 && `not read: ${notRead.map((item) => `${item.language} ${plural(item.files, 'file')}`).join(', ')}`,
  ].filter(Boolean).join(' · ');
  const text = span('facts-text', items, { title: items });
  node.replaceChildren(text, ...buttons);
  node.hidden = false;
}

const utcMinute = (text) => `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;

function snapshotLine(data) {
  let commit = 'no commit yet';
  if (data.commit) {
    commit = `commit ${data.commit.id.slice(0, 7)}`;
    if (data.uncommitted) commit += ', with changes that are not committed';
  }
  const shared = data.mode === 'shared';
  const stops = shared && data.stops ? ` · this link stops on ${utcMinute(data.stops)}` : '';
  return span('snapshot', [
    strong(shared ? 'Shared snapshot' : 'Snapshot'),
    ` · ${commit} · made ${utcMinute(data.made)}${stops}`,
  ]);
}

function showNote(node, data, change, state, notices, impact, label, routes) {
  const { view, sel } = state;
  const help = (text) => span('help', text);
  node.replaceChildren();
  append(node, [
    data.mode !== 'local' && snapshotLine(data),
    view === 'change' && changeSummary(data, change?.level(state.open)),
    view === 'impact' && sel === null && help('Select a part to see what can break if you change it.'),
    view === 'impact' && impact && impactLine(label, impact, routes),
    view !== 'impact' && byId('map').matches('.many-lines') && help('Select a part to see its lines.'),
    view === 'change' && data.mode === 'local' && !data.served && help('This page has no list of commits. Run ikarita open in a terminal to see it.'),
    notices.concat(data.unread?.[view] || []).map((text) => span('notice', text)),
  ]);
  node.hidden = !node.firstChild;
}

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
    ['line quiet', 'a part or a relation that did not change: quieter, or hidden in a picture with many lines'],
  ],
  impact: [
    ['box i-usedby direct', '▲ used by, direct: it uses the selected part'],
    ['box i-usedby indirect', '▲ used by, indirect: through other parts. Point at it to see the way.'],
    ['box i-uses direct', '▼ uses, direct: the selected part uses it'],
    ['box i-uses indirect', '▼ uses, indirect: through other parts'],
  ],
};

function sample(classes) {
  if (classes === 'stale') return span('sample word-sample', NOT_UPDATED);
  if (classes === 'none') return span('sample word-sample none', 'no description yet');
  if (classes.startsWith('role ')) return roleSign(classes.slice(5), null);
  const node = span(`sample ${classes}`);
  put(node, 'aria-hidden', 'true');
  const sign = { 'line m-new': '+', 'line m-removed': '−' }[classes];
  if (sign) append(node, span('sign-sample', sign));
  return node;
}

function noDescriptionEntry(data) {
  const code = data.now.parts.filter((part) => isCode(part) && !hasFiles(part));
  const n = code.filter((part) => !part.description).length;
  return n > 0 ? [['none', `The part has no description. This map has ${n} of ${plural(code.length, 'part')} with no description.`]] : [];
}

function roleEntries(data) {
  const entries = {
    outside: 'An outside service: a service of another owner that the code calls.',
    job: 'A job: code that runs on a time or on a message, not on a request.',
  };
  return Object.keys(ROLE_SIGNS).filter((role) => data.now.parts.some((part) => part.role === role))
    .map((role) => [`role ${role}`, entries[role]]);
}

const WAY_ENTRIES = [
  ['line', 'A step of this address uses this line.'],
  ['line dashed', 'Each step that uses this line says `Perhaps` in the card.'],
];

function showLegend(node, button, data, view, places, follows) {
  const has = (test) => places.boxes.some(test);
  const entries = [].concat(
    places.contains ? FRAME_ENTRIES : [],
    has((place) => place.part.startsWith('dir:') && place.look !== 'frame') ? [FOLDER_ENTRY] : [],
    places.open && has((place) => place.band.endsWith('level')) ? [OUTSIDE_ENTRY] : [],
    follows && view === 'structure' ? [] : VIEW_ENTRIES[view], follows ? WAY_ENTRIES : [], roleEntries(data), noDescriptionEntry(data),
  );
  node.replaceChildren(
    div('legend-head', [element('h2', 'legend-heading', 'Marks in this view'), cardButton('Close', false, () => {
      button.focus();
      button.click();
    })]),
    ul('legend-entries', entries.map(([classes, words]) => li(
      classes === 'stale' || classes === 'none' ? 'word-entry' : null,
      [sample(classes), span('words', withCode(words))]))),
    para('legend-version', 'Version: ikarita 0.1.0-alpha.67'),
    olderMap() ? para('legend-older', withCode(`The map files in \`docs/ikarita/\` were made by ikarita ${olderMap()}. Run \`ikarita map\` or commit to update them.`)) : '',
  );
}

const tabs = () => nodes(document, '#views [role="tab"]');

function showTabs(view) {
  for (const tab of tabs()) put(tab, 'aria-selected', tab.dataset.view === view);
}

function startTabs(show) {
  for (const tab of tabs()) on(tab, 'click', () => show(tab.dataset.view));
}

function makeLegendButton(panel, draw) {
  const button = actionButton('tool legend-button', 'Legend', () => {
    if (panel.contains(document.activeElement)) button.focus();
    panel.hidden = !panel.hidden;
    put(button, 'aria-expanded', !panel.hidden);
    draw();
  }, { 'aria-controls': panel.id, 'aria-expanded': 'false' });
  if (olderMap()) {
    flag(button, 'older');
    button.title = 'The map files in docs/ikarita/ are older than ikarita 0.1.0-alpha.67';
  }
  return button;
}

function startGround() {
  const root = document.documentElement;
  const buttons = nodes(document, '#ground button');
  const show = () => buttons.forEach((button) => put(button, 'aria-pressed', button.dataset.ground === root.dataset.ground));
  for (const button of buttons) {
    on(button, 'click', () => {
      root.dataset.ground = button.dataset.ground;
      keep('ikarita.ground', button.dataset.ground);
      show();
    });
  }
  show();
}

const olderMap = () => pick(document, 'meta[name="ikarita-map-older"]')?.content;

const TREE_KEY = 'ikarita.tree';

function showPath(node, data, parts, open, root, actions, flash) {
  const name = [root === null && span('crumb-kind', 'repository'), ' ', data.repository];
  const chain = [];
  for (let part = parts.get(open); part; part = parts.get(part.parent)) if (part.name !== root) chain.unshift(part);
  const item = (content, title, action) => actionButton('crumb', content, (event) => action(event.detail === 0), title && { title });
  const current = (button) => { button.className = flash ? 'crumb current flash' : 'crumb current'; };
  const top = item(name, 'Go to the top of the repository', (keyboard) => actions.go(null, keyboard));
  if (chain.length === 0) current(top);
  node.replaceChildren(top);
  for (const part of chain) {
    const content = [span('crumb-kind', part.word), ' ', part.label];
    const last = part.name === open;
    const button = last ? item(content, null, actions.keep) : item(content, `Go to ${part.label}`, (keyboard) => actions.go(part.name, keyboard));
    if (last) {
      current(button);
      put(button, 'aria-current', 'location');
    }
    append(node, [span('crumb-sign', '›', UNSAID), button]);
  }
}

function startPartsButton(button, main, aside, changed) {
  let shown = (kept(TREE_KEY) || (matchMedia('(max-width: 760px)').matches && 'hidden')) !== 'hidden';
  let held = false;
  const apply = () => {
    const on = shown && !held;
    aside.hidden = !on;
    flag(main, 'no-aside', !on);
    put(button, 'aria-pressed', on);
  };
  on(button, 'click', () => {
    shown = held || !shown;
    held = false;
    keep(TREE_KEY, shown ? 'shown' : 'hidden');
    apply();
    changed();
  });
  apply();
  return {
    hold(on) {
      held = on;
      apply();
    },
  };
}

function levelWords(data, parts, level, open) {
  const count = plural(level.facts.parts, 'part');
  if (open === null) return `${data.repository}, ${count}`;
  return `${parts.get(open).word} ${parts.get(open).label}, ${count} inside`;
}

const ROW_TEXT = /^(?:(\d*)([-+~?]?)\/)?(.+?)(\/?)$/s;

const OUTSIDE = '//';

function treeModel(data, changed) {
  const { words, rows } = data.tree;
  const parts = [...data.now.parts, ...(data.change?.removedParts || [])];
  const left = new Set(changed ? parts : data.now.parts);
  const nodes = new Map();
  const paths = new Map();
  const add = (parent, key, label, fields) => {
    const node = { key, parent, keys: [key], label, why: '', title: '', part: null, folder: false, sign: '', children: [], ...fields };
    node.steps = [{ name: label, part: node.part, title: node.title }];
    nodes.set(key, node);
    if (parent !== null) nodes.get(parent).children.push(key);
    return node;
  };
  const addPart = (parent, part) => add(parent, part.name, part.label, { part, alone: true, title: partName(part) });
  const own = (list) => list.map((at) => (left.delete(parts[at]) ? parts[at] : null));
  const under = (key, list) => list.forEach((part) => { if (part) addPart(key, part).why = part.word; });
  const numbers = (list, at) => {
    let end = at;
    while (typeof list[end] === 'number') end += 1;
    return list.slice(at, end);
  };
  const isLost = (at) => !changed && at >= data.now.parts.length && parts[at].role === 'app';
  const leadsTo = (items, found) => (parts[found[0]] ? isLost(found[0]) : found.some(isLost)
    || items.some((item, i) => (Array.isArray(item) ? leadsTo(item.slice(1), numbers(item, 1)) : typeof item === 'string' && leadsTo([], numbers(items, i + 1)))));
  const read = (parent, items, above, owner) => {
    for (let i = 0; i < items.length; i += 1) {
      const folder = Array.isArray(items[i]);
      const list = folder ? items[i] : items;
      const start = folder ? 1 : i + 1;
      const [, word, sign, name, slash] = ROW_TEXT.exec(list[start - 1]);
      const found = numbers(list, start);
      if (!folder) i += found.length;
      if (sign === '-' && !changed) {
        nodes.get(parent).lost ||= leadsTo(folder ? list.slice(1) : [], found);
        continue;
      }
      const path = above + name;
      const [part = null, ...more] = own(found);
      if (!folder) for (const item of [part, ...more]) if (item && !item.code.path) item.code.path = path;
      const same = part && [path, path.replace(/\.\w+$/, '')].some((text) => `/${text}`.endsWith(`/${part.label}`));
      const why = part ? [!same && part.label, words[word]].filter(Boolean).join(', ')
        : (words[word] ?? (folder || !owner ? '' : `part of ${partName(owner)}`));
      const node = add(parent, part ? part.name : `${folder ? 'dir:' : '/'}${path}`, name + slash,
        { part, folder, sign, why, title: dotted([path + slash, part ? partName(part) : why]) });
      paths.set(path, node.key);
      if (isLost(found[0])) nodes.get(parent).lost = true;
      if (!parts[found[0]] && found.some(isLost)) node.lost = true;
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
    [...left].sort((a, b) => byLabel(a, b) || codeOrder(a.name, b.name)).forEach((part) => addPart(OUTSIDE, part));
  }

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

  const opened = ['', OUTSIDE];
  const leads = (key) => {
    const node = nodes.get(key);
    if (node.part) return node.part.role === 'app';
    const found = node.children.map(leads).includes(true) || node.lost;
    if (found && key !== '') opened.push(key);
    return found;
  };
  leads('');
  return { nodes, paths, opened };
}

function treeModels(data) {
  const change = once(() => treeModel(data, true));
  return { plain: treeModel(data, false), get change() { return change(); } };
}

function makeTree(aside, world) {
  const tree = div('tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  const say = para('tree-say', null, { role: 'status' });
  aside.replaceChildren(div('aside-label', 'Parts'), tree, say);
  const { models } = world;
  const expanded = new Set(models.plain.opened);
  const openChange = once(() => models.change.opened.filter((key) => !models.plain.opened.includes(key)).forEach((key) => expanded.add(key)) || true);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const model = () => (state.view === 'change' ? models.change : models.plain);
  const nodeOf = (key) => model().nodes.get(key);
  const keyOf = (name) => (nodeOf(name) || (nodeOf('').carries === name && nodeOf('')))?.key ?? null;
  const rowOf = (key) => (key === null ? null : pick(tree, `[data-key="${CSS.escape(key)}"]`));
  const rows = () => nodes(tree, '.row');
  const above = (name) => {
    const keys = [];
    const start = nodeOf(keyOf(name));
    for (let node = start && start.parent !== null ? nodeOf(start.parent) : null; node; node = node.parent === null ? null : nodeOf(node.parent)) keys.unshift(node.key);
    return keys;
  };
  const target = (node, event) => {
    const name = event?.target.closest('[data-step]');
    if (name) return name.dataset.step;
    return node.part ? node.part.name : node.keys.findLast(world.isBox) || null;
  };
  const ownMark = (node) => {
    if (node.part || node.carries) return node.keys.map((key) => world.markOf(key || node.carries)).findLast(Boolean);
    const mark = state.view === 'change' && CHANGE_MARKS[SIGN_MARKS[node.sign]];
    return mark ? { ...mark, sign: mark.word[0] } : null;
  };
  const marksBelow = (node) => node.children.map(nodeOf).flatMap((child) => [ownMark(child) || [], marksBelow(child)].flat());
  const isOpen = (node) => node.keys.includes(state.open) || (node.key === '' && [world.top, node.carries].includes(state.open));

  const markNode = (mark) => mark && span(`tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word });

  function row(node, depth) {
    const { key } = node;
    const has = node.children.length > 0;
    const open = expanded.has(key);
    const selected = state.sel !== null && node.keys.includes(state.sel);
    const top = key === '' || key === OUTSIDE;
    const item = div('row', null, {
      'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1, 'aria-selected': selected, ...(has && { 'aria-expanded': open }),
    });
    item.style.paddingLeft = `${8 + 13 * depth}px`;
    for (const [name, on] of Object.entries({
      open: isOpen(node), selected, repository: key === '', outside: key === OUTSIDE, bare: node.bare && !top,
      file: !node.folder && !node.part, removed: node.sign === '-' || (node.part && world.removed.has(node.part.name)),
    })) flag(item, name, Boolean(on));
    if (node.keys.includes(state.open)) put(item, 'aria-current', 'location');
    const names = node.steps.map((step) => {
      const [, name, slash] = /^(.*?)(\/?)$/s.exec(step.name);
      const part = node.steps.length > 1 && step.part;
      return span(null, [name, slash && span('slash', slash)], part && { 'data-step': part.name, title: step.title });
    });
    const href = !world.read && key[0] === '/' && !/[-?]/.test(node.sign) && codeHref(world.links, { path: key.slice(1), line: null });
    append(item, [
      key === '' ? span('repo-icon', null, UNSAID)
        : span(`chev${has ? '' : ' none'}${open ? ' turned' : ''}`, has ? '›' : null, UNSAID),
      !top && (node.alone ? partIcon(node.part) : pathIcon(node.folder)),
      href ? codeLink(names, { title: node.title, href, tabindex: -1 }, 'name') : span('name', names, { title: node.title }),
      href && outSign(),
      node.why && span('why', node.why),
      markNode(ownMark(node) || (has && !open && state.view !== 'structure' && folderMark(state.view, marksBelow(node)))),
    ]);
    return item;
  }

  const shownRow = (focus) => [focus, keyOf(state.sel), keyOf(state.open), ''].map(rowOf).find(Boolean);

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
    const first = shownRow(focusKey);
    focusKey = first.dataset.key;
    first.tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  function markFromMap(part, on) {
    for (const item of nodes(tree, '.lit, .hint')) item.classList.remove('lit', 'hint');
    lit = on ? part : null;
    if (!on) return;
    if (rowOf(keyOf(part))) flag(rowOf(keyOf(part)), 'lit');
    else {
      const key = above(part).reverse().find((item) => rowOf(item));
      if (key !== undefined) flag(rowOf(key), 'hint');
    }
  }

  function reveal(item) {
    const area = rectOf(aside);
    const box = rectOf(item);
    if (box.top < area.top) aside.scrollTop -= Math.ceil(area.top - box.top);
    else if (box.bottom > area.bottom) aside.scrollTop += Math.ceil(box.bottom - area.bottom);
  }

  function show(next) {
    const moved = next.open !== state.open || next.sel !== state.sel;
    state = next;
    if (state.view === 'change') openChange();
    if (moved) {
      for (const part of [state.open, state.sel]) if (part !== null) above(part).forEach((key) => expanded.add(key));
      if (!tree.contains(document.activeElement)) focusKey = null;
    }
    render();
    if (moved && (state.sel !== null || state.open !== world.home)) reveal(shownRow(null));
  }

  function toggle(key) {
    if (!expanded.delete(key)) expanded.add(key);
    focusKey = key;
    render();
  }
  function unfold(name) {
    const key = keyOf(name);
    if (key === null) return;
    above(name).forEach((item) => expanded.add(item));
    expanded.add(key);
    focusKey = key;
    render();
    focusRow(rowOf(key));
  }
  const act = (key, event) => {
    const node = nodeOf(key);
    const name = target(node, event);
    focusKey = key;
    if (key === '') world.show(null);
    else if (name !== null) {
      if (!node.part && node.children.length > 0 && (canOpen(key) || state.sel !== name || !expanded.delete(key))) expanded.add(key);
      world.show(name);
    }
    else if (node.children.length > 0) toggle(key);
    else {
      focusRow(rowOf(key));
      if (node.folder || node.sign === '-') return;
      const link = pick(rowOf(key), 'a');
      if (world.read) world.read(key.slice(1));
      else if (link) link.contains(event?.target) || link.click();
      else say.textContent = 'To read a file, run "ikarita open" on your own computer.';
    }
  };
  const canOpen = (key) => target(nodeOf(key)) !== null && world.canOpen(target(nodeOf(key)));
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  let last, count;
  on(tree, 'click', (event) => {
    const key = event.target.closest('.row')?.dataset.key;
    if (key === undefined) return;
    const chevron = event.target.closest('.chev:not(.none)');
    count = event.detail > 1 && key === last ? count + 1 : 1;
    last = !chevron && key;
    if (count === 2 && canOpen(key)) world.open(target(nodeOf(key), event), false);
    if (count > 1 && (canOpen(key) || !nodeOf(key).part)) return;
    if (chevron) toggle(key);
    else act(key, event);
  });
  on(tree, 'keydown', (event) => {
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
      End: () => focusRow(all.at(-1)),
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
  return { show, markFromMap, unfold };
}

function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : span('count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

const notKnown = (title, lines) => section('not-known', title, null, ul('not-known-list', lines.map((text) => li(null, text))));

const moreRows = (words, rows) => element('details', 'more-items', [element('summary', null, words), rows]);

function longList(cls, rows) {
  return [ul(cls, rows.slice(0, 30)),
    rows.length > 30 && moreRows(`and ${rows.length - 30} more`, ul(cls, rows.slice(30)))];
}

function neighboursOf(part, { levels, relations, parts, top }) {
  const level = levels.get(part.parent ?? (isCode(part) && part.name !== top ? top : null));
  const lines = (level ? level.lines : []).filter((line) => !line.removed && parts.has(line.to));
  const frames = level ? framesOf(level, parts) : new Map();
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name && !frames.has(item[other]))
    .map((item) => ({ part: item[other], line: item, direct: directOf(item, relations), reads: folderReads(item, parts, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const indirect = (forward) => [...walkFrom(level ? walkSeeds(level, part.name) : [], walkLines(lines), forward, frames)].filter(([name, depth]) => depth > 1 && parts.has(name) && !frames.has(name) && !isIn(parts, name, part.name)).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

const partLink = (part, cls, go) => actionButton(`part-link ${cls}`, [span('link-kind', part.word), ' ', part.label], () => go(part.name));

function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct, reads }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return li('neighbour', [
      div('neighbour-head', [
        span(`line-sample ${how}`, null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      div('how', withCode(`${how}: ${foundWords(line, direct, reads)}`)),
      div('places', (direct ? direct.found : []).map((found) => placeNode(world, found.place))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? ul('neighbours', rows) : noneHere('None in this picture.'),
    indirect > 0 && para('indirect-count', `Indirect: ${plural(indirect, 'more part')}, through the parts above.`),
  ]);
}

const insideParts = (name, all) => [...all.values()].filter((part) => part.name !== name && isIn(all, part.name, name));

const badgeOf = (name) => INTERFACE_BADGES.findIndex((word) => word.toLowerCase() === name);

function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : badgeOf(item.item.interface));
  const [p, q] = [a.item.place, b.item.place];
  return rank(a) - rank(b) || codeOrder(a.item.label, b.item.label) || codeOrder(p.path, q.path)
    || (p.line ?? -1) - (q.line ?? -1);
}

function entrySection(part, world) {
  const items = [];
  const owners = [part, ...insideParts(part.name, world.parts)];
  for (const owner of owners) {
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
  const numberOf = (item) => [world.reach.numbers.get(item)].find((number) => world.ways.routes.has(number));
  const row = ({ item, owner, page, change }) => {
    const number = numberOf(item);
    const isLink = number !== undefined;
    const label = isLink ? item.label.replace(/^ANY /, '') : item.label;
    return li('entry', [
      div('entry-head', [
        span('badge entry-badge', page ? 'Page' : INTERFACE_BADGES[badgeOf(item.interface)] || item.interface),
        isLink ? actionButton('place link entry-label', breakable(label), followRoute(owner, number, world), { title: FOLLOW, 'aria-label': `Follow ${label}` }) : span('entry-label', breakable(label)),
        change && span(`item-chip m-${change}`, change),
      ]),
      div('entry-place', [
        owner !== part && div(null, partLink(owner, 'owner', world.go)),
        placeNode(world, item.place, change === 'removed', undefined, isLink ? 'place' : undefined),
      ]),
    ]);
  };
  const list = (some) => longList('entry-list', some.map(row));
  items.sort(itemOrder);
  const title = 'Entry points and pages';
  return (part.role === 'app' || items.length > 30) && items.some(({ item }) => numberOf(item) !== undefined)
    ? findSection('entries', title, null, (finds) => {
      const found = items.filter(({ item }) => finds(item.label.replace(/^\S+ /, '')));
      return [found.length, list(found)];
    }, 'button.entry-label')
    : section('entries', title, items.length, list(items));
}

function insideSection(part, world) {
  const items = part.folder.items.map((name) => world.parts.get(name)).sort(byLabel);
  const count = part.folder.relations;
  return section('inside-items', 'Inside', items.length, [
    ul('inside-list', items.map((item) => li(null, partLink(item, 'inside-part', world.show)))),
    count > 0 && para('inside-relations', `${plural(count, 'relation')} between the parts inside.`),
  ]);
}

const pathOfRow = ({ key, folder }) => `${key.replace(/^(dir:|\/)/, '')}${folder ? '/' : ''}`;

const listRows = (node, world, note) => longList('inside-list rows', node.children.map((key) => {
  const child = world.nodes.get(key);
  const { part, children, folder, label } = child;
  const words = note(child);
  const end = words && words !== node.why && span('item-text', words);
  const name = pathName(label, 'row-name');
  let own = part ? partLink(part, 'inside-part', world.show) : world.parts.has(key) && actionButton('part-link', name, () => world.show(key));
  if (!own && children.length > 0) {
    own = moreRows([span('chev', '›', UNSAID), name, end], null);
    on(own, 'toggle', () => append(own, listRows(child, world, note)), { once: true });
    return li(null, own);
  }
  own ||= openNode(world, { path: pathOfRow(child), line: null }, name, 'part-link');
  if (own?.href && (folder || !world.read)) own.append(outSign());
  return li(null, [own || name, end]);
}));
const folderRows = (node, world, note) => node.children.length > 0 && section('inside-items', 'Inside', node.children.length, listRows(node, world, note));

function quietSections(part, world) {
  const { why } = part.quiet;
  return [
    reachSection(part, world),
    why && section('about', 'Why it has no part on the map', null, para(null, `${why[0].toUpperCase()}${why.slice(1).replace(/\.$/, '')}.`)),
    folderRows(part.quiet, world, (node) => routeCount(node, world) || node.why),
  ];
}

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
    const path = pathOfRow(child);
    const chosen = [...world.parts.values()].filter((item) => item.role === 'data' && chooser(item) === path).map((item) => item.label);
    const count = (users.get(path) || []).size;
    return dotted([chosen.length > 0 && `chooses ${chosen.join(', ')}`, count && plural(count, 'part uses it', 'parts use it')]);
  });
}

const chooser = (part) => part.facts.find((fact) => fact.name === 'schema' || fact.name === 'default-of')?.value.replace(/:\d+$/, '');

const nearestApp = (part, parts) => [part, ...partsAbove(part, parts)].find((up) => up.role === 'app');
const pictureOfAddress = ({ owner }, parts, levels) => [nearestApp(owner, parts)?.name].find((name) => levels.has(name));

function routeFinder(text) {
  const asked = text.trim().replace(/^[a-z]+:\/\/[^/]*/i, '').replace(/[?#].*$/, '').replace(/(.)\/$/, '$1').toLowerCase();
  return (path) => {
    const pattern = path.toLowerCase().split(/(\/?\{[^}]*\}|\*+)/).map((piece, at) => (at % 2 === 0 ? piece.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
      : piece[0] === '*' ? '.*' : piece.endsWith('?}') ? '(/?[^/]+)?' : `${piece[0] === '/' ? '/' : ''}[^/]+`)).join('');
    return path.toLowerCase().includes(asked) || new RegExp(`^${pattern}/?$`).test(asked);
  };
}

function routeGroups(routes, ways) {
  const rows = new Map();
  for (const { owner, item: { label, page = '—' }, number } of routes) {
    const [method, path] = label.includes(' ') ? label.split(/ (.*)/s) : ['ANY', label];
    const code = ways.code.get(number);
    const key = [owner.name, path, page, code?.path, code?.name].join('\n');
    const row = rows.get(key) || { owner, path, page, methods: '', number: ways.routes.has(number) ? number : null };
    if (method !== 'ANY') row.methods += ` ${method}`;
    rows.set(key, row);
  }
  return [...rows.values()].sort((a, b) => codeOrder(a.owner.code.path || '', b.owner.code.path || '') || codeOrder(a.path, b.path));
}

function routeTitle(number, { reach, ways }) {
  const { owner, item } = reach.routes[number];
  const row = routeGroups(reach.routes.filter((route) => route.owner === owner), ways).find((own) => own.number === number);
  return row ? `${row.methods} ${row.path}`.trim() : item.label;
}

const FOLLOW = 'Follow this address';

const followRoute = (owner, number, world) => (event) => (number === null ? world.go(owner.name) : world.follow(number, event.detail === 0));

function routeList(rows, world, paged = true) {
  const words = (cls, text) => span(cls, breakable(text, /(?<=[/_])/));
  const owners = [...new Set(rows.map((row) => row.owner))];
  return owners.map((owner) => {
    const own = rows.filter((row) => row.owner === owner);
    const cls = own.some(({ number }) => number !== null) ? 'owner' : 'owner link';
    return div('route-group', [
      div(null, [partLink(owner, cls, world.go), owners.some((other) => other !== owner && other.label === owner.label) && span('owner-path', placeNode(world, { path: owner.code.path, line: null }, false, undefined, 'place'))]),
      own.map(({ path, page, methods, number }) => actionButton('route', [
        span(null, [words('route-url', path), span('route-method', methods)]),
        paged && words('route-page', page),
      ], followRoute(owner, number, world), { title: number === null ? `Select ${owner.label}` : FOLLOW })),
    ]);
  });
}

function findSection(name, title, hint, rowsOf, cls) {
  const list = element('div');
  const field = element('input', 'route-field', null, { placeholder: 'Paste or type a URL', 'aria-label': 'Paste or type a URL', spellcheck: 'false' });
  const card = section(name, title, '', [field, hint, list]);
  const draw = () => {
    const [size, rows] = rowsOf(routeFinder(field.value));
    list.replaceChildren();
    append(list, size > 0 ? rows : noneHere('No route of this app has this URL.'));
    pick(card, '.count-chip').textContent = size;
  };
  on(field, 'input', draw);
  on(field, 'keydown', (event) => {
    const all = nodes(list, cls);
    const only = all.length > 1 ? all.filter((row) => !row.textContent.includes('*')) : all;
    if (event.key !== 'Enter' || only.length !== 1) return;
    event.preventDefault();
    only[0].click();
  });
  draw();
  return card;
}

function routesSection(part, world) {
  if (!hasFact(part, 'urls')) return null;
  const app = nearestApp(part, world.parts);
  const rows = routeGroups(world.reach.routes.filter(({ owner, left }) => !left && nearestApp(owner, world.parts) === app), world.ways);
  const paged = rows.some(({ page }) => page !== '—');
  const hint = paged && para('route-hint', 'At the left the URL, at the right the page that it shows (— is no page).');
  const own = parseInt(hasFact(part, 'urls').value, 10);
  const others = new Set(rows.map((row) => row.path)).size - own;
  const where = others > 0 && para('route-hint', `${part.label} has ${own} of them. ${others === 1 ? '1 is in another file' : `${others} are in other files`}.`);
  return findSection('routes', 'All routes', [where, hint], (finds) => {
    const found = rows.filter((row) => finds(row.path));
    return [new Set(found.map((row) => row.path)).size, routeList(found, world, paged)];
  }, '.route');
}

const REACH_ROWS = 16;

function readReach(data, parts, { paths, nodes }) {
  const all = data.now.parts.map((part) => parts.get(part.name));
  const routes = all.flatMap((owner) => owner.entryPoints.filter((item) => item.interface === 'rest').map((item) => ({ owner, item })));
  routes.push(...all.flatMap((owner) => owner.pages.map((item) => ({ owner, item, page: true }))));
  const files = data.reach || [];
  const own = new Map(files);
  routes.forEach((route, number) => {
    route.number = number;
    const [sure] = route.page ? own.get(route.owner.code.path) || [[]] : [];
    route.left = Boolean(route.page) && !holdsNumber(sure, number);
  });
  const changed = (data.change ? data.change.parts : []).filter((item) => item.change === 'changed' || item.change === 'new');
  const signs = new Set([...paths].filter(([, key]) => !nodes.get(key).folder && nodes.get(key).sign).map(([path]) => path));
  return {
    routes, files, signs,
    can: new Set(data.canReach || []),
    numbers: new Map(routes.map(({ item, number }) => [item, number])),
    apps: new Map(),
    totals: new Map(),
    notFollowed: data.notFollowed || [],
    changed: new Set([
      ...changed.flatMap((item) => item.files || []),
      ...files.map(([path]) => path).filter((path) => signs.has(path)),
    ]),
  };
}

const pathOfRoute = ({ item }) => item.label.replace(/^\S+ /, '');
const pathsOf = (routes) => new Set(routes.map(pathOfRoute));

function appRoutes(part, world) {
  const [first] = part.quiet ? routeNumbers(part, world).keys() : [];
  const app = (isCode(part) || part.folder || part.quiet) && nearestApp(first === undefined ? part : world.reach.routes[first].owner, world.parts);
  if (!app || hasFact(part, 'urls')) return null;
  const { apps, routes, can } = world.reach;
  if (!apps.has(app)) {
    const all = new Set(insideParts(app.name, world.parts).concat(app));
    let mine = routes.map(({ owner, left }) => !left && all.has(owner));
    const isLibrary = can.size > 0 && !mine.includes(true);
    if (isLibrary) {
      const users = new Set([...routeNumbers(app, world).keys()].map((number) => nearestApp(routes[number].owner, world.parts)));
      mine = routes.map(({ owner, left }) => !left && users.has(nearestApp(owner, world.parts)));
    }
    apps.set(app, { mine, isLibrary });
  }
  const { mine, isLibrary } = apps.get(app);
  return mine.includes(true) && (app !== part || isLibrary) ? mine : null;
}

const codeOf = (part, world) => new Set([part, ...insideParts(part.name, world.parts)].map(({ code }) => code.path));

function holdsPath(part, world) {
  const folder = `${pathOf(part)}/`;
  const files = codeOf(part, world);
  return (path) => files.has(path) || path.startsWith(folder);
}

function routeNumbers(part, world, changed, holds = part && holdsPath(part, world)) {
  const found = new Map();
  for (const [path, runs] of world.reach.files) {
    if ((holds && !holds(path)) || (changed && !world.reach.changed.has(path))) continue;
    runs.forEach((list, unsure) => eachNumber(list, (number) => found.set(number, found.get(number) || !unsure)));
  }
  return found;
}

const halves = (all, test) => [true, false].map((is) => all.filter((item) => test(item) === is));

function checkList(numbers, mine, { routes, totals }) {
  const all = [...numbers.keys()].filter((number) => mine[number]).sort((a, b) => a - b);
  const [sure, others] = halves(all, (number) => numbers.get(number)).map((own) => own.map((number) => routes[number]));
  if (!totals.has(mine)) totals.set(mine, pathsOf(routes.filter((route, number) => mine[number])).size);
  const paths = pathsOf(sure);
  const unsure = others.filter((route) => !paths.has(pathOfRoute(route)));
  return { sure, unsure, words: paths.size > 0 ? `${paths.size} of ${plural(totals.get(mine), 'route')}` : approximate(pathsOf(unsure).size) || null };
}

const approximate = (size) => size > 0 && `${size} approximate`;

const isFollowed = (mine, { files }) => files.some(([, runs]) => runs.some((list) => mine[list[0]]));

const isCan = (mine, { can, routes }, { parts }) => can.size > 0 && routes.some(({ owner }, number) => mine[number] && can.has(nearestApp(owner, parts).name));

const changedWords = (files, names) => (files.length === 1 ? files[0].split('/').slice(-names).join('/') : `one of the ${files.length} changed files`);

function usedWords(part, world, changed, can) {
  if (!changed) {
    if (!can) return pathOf(part) === part.code.path ? 'it' : 'a file of this folder';
    return part.quiet || codeOf(part, world).size > 1 || hasFiles(part) ? `a file of this ${part.word}` : 'this file';
  }
  const files = [...world.reach.changed].filter(holdsPath(part, world));
  return changedWords(files, can ? 2 : 1);
}

function routeCount(node, world) {
  const path = node.title.split(' · ')[0];
  const numbers = routeNumbers(null, world, false, (file) => (node.folder ? file.startsWith(path) : file === path));
  const [exact, all] = [true, false].map((only) => pathsOf([...numbers.keys()].filter((number) => !only || numbers.get(number)).map((number) => world.reach.routes[number])).size);
  return exact > 0 ? plural(exact, 'route', 'routes') : approximate(all);
}

function missingWords(part, world) {
  const app = nearestApp(part, world.parts);
  const { files, notFollowed } = world.reach;
  const own = app && !hasFiles(part) && !answers(part, world) && notFollowed.find(([name]) => name === app.name);
  const holds = own && holdsPath(part, world);
  if (!own || ![[part.code.path], ...files].some(([path]) => path.endsWith(own[1]) && holds(path))) return null;
  return para('not-in-list', own[2]);
}

const byAddress = (a, b) => codeOrder(a.path, b.path);

function foldAddresses(rows, all) {
  const starts = (path) => path.split('/').slice(1).filter(Boolean).reduce((found, part) => [...found, `${found[found.length - 1]}/${part}`], ['']);
  const count = (list) => {
    const found = new Map();
    for (const { path } of list) for (const start of starts(path)) found.set(start, (found.get(start) || 0) + 1);
    return found;
  };
  const total = count(all);
  if (rows.length < all.length && rows.length <= REACH_ROWS) return rows.sort(byAddress);
  const folded = new Map();
  const mine = count(rows);
  for (const row of rows) {
    const start = starts(row.path).find((path) => mine.get(path) > 2 && mine.get(path) === total.get(path));
    const key = start === undefined ? row : start;
    if (!folded.has(key)) folded.set(key, start === undefined ? row : { path: start && `${start}/…`, rows: [] });
    if (start !== undefined) folded.get(key).rows.push(row);
  }
  return [...folded.values()].sort(byAddress);
}

const pathsIn = (rows) => new Set(rows.flatMap((row) => row.rows || row).map((row) => row.path)).size;

function addressList(rows, world) {
  return rows.map((row) => {
    const { path, methods, owner, number, rows: inside } = row;
    const what = inside ? plural(pathsIn(inside), 'route') : owner.pages.some((page) => page.label === path) && !methods ? 'page' : methods.trim() || 'each method';
    const button = actionButton('route', [
      span('route-url', breakable(path || 'Every address', /(?<=[/_])/)),
      span('route-page', what),
    ], inside ? () => button.replaceWith(...addressList(inside, world)) : followRoute(owner, number, world),
    { title: inside ? 'Show each address' : number === null ? `Select ${pathOf(owner)}` : FOLLOW });
    return button;
  });
}

function reachSection(part, world) {
  const changed = world.view === 'change';
  if (!changed && world.view !== 'impact') return null;
  const mark = changeOf(part, world);
  if (changed && !(mark ? mark.change === 'changed' || mark.change === 'new' || mark.changedInside
    : part.quiet && [...world.reach.changed].some(holdsPath(part, world)))) return null;
  const mine = appRoutes(part, world);
  if (!mine) return null;
  const show = (count, ...content) => section('to-check', 'Addresses to check', count, content);
  if (!isFollowed(mine, world.reach)) {
    return changed || nearestApp(part, world.parts).outputs.includes('library') || answers(part, world) ? null
      : show(null, noneHere(NO_ADDRESSES));
  }
  const numbers = routeNumbers(part, world, changed);
  const can = isCan(mine, world.reach, world);
  const used = usedWords(part, world, changed, can);
  const missing = missingWords(part, world);
  if (numbers.size === 0) return show(null, noneHere(`The map found no route that ${can ? 'can use' : 'uses'} ${used}.`), missing);
  return show(...checkRows(numbers, mine, used, can, world), missing);
}

function checkRows(numbers, mine, used, can, world, most = REACH_ROWS) {
  const { sure, unsure, words } = checkList(numbers, mine, world.reach);
  const own = world.reach.routes.some((route) => route.page && mine[route.number]);
  const [exact, others] = [sure, unsure].map((routes) => routeGroups(routes, world.ways));
  const rows = own ? foldAddresses(exact, routeGroups(world.reach.routes.filter((route) => mine[route.number]), world.ways)) : exact;
  const list = own ? addressList : (found) => routeList(found, world, !can);
  const paged = (all) => {
    const shown = new Set([...new Set(all.map((row) => row.path))].slice(0, most));
    const [first, rest] = halves(all, (row) => shown.has(row.path));
    return [list(first, world), rest.length > 0 && moreRows(`+${pathsIn(rest)} more`, list(rest, world))];
  };
  const more = others.length > 0 && moreRows(`${rows.length > 0 ? '+' : ''}${approximate(pathsIn(others))}: the code does not say it for sure`, paged(others));
  if (more && rows.length === 0) more.open = true;
  const use = `${can ? 'can use' : 'uses'} ${used}`;
  const hints = [
    rows.length > 0 ? `${rows[0].path ? 'Each of these routes' : 'Each route of the app'} ${use}.`
      : `The map found no route that ${use} for sure.`,
    can && '"Can" means: the code of the route can reach it. A request does not always do it.',
  ];
  return [words, [para('route-hint', hints.filter(Boolean).join(' ')), paged(rows), more]];
}

function checkSection(world, most) {
  const { changed, files, routes } = world.reach;
  const numbers = routeNumbers(null, world, true);
  if (numbers.size === 0) return null;
  const appOf = ({ owner }) => nearestApp(owner, world.parts);
  const apps = new Set([...numbers.keys()].map((number) => appOf(routes[number])));
  const mine = routes.map((route) => !route.left && apps.has(appOf(route)));
  const words = changedWords(files.map(([path]) => path).filter((path) => changed.has(path)), 2);
  return section('to-check', 'Addresses to check', ...checkRows(numbers, mine, words, isCan(mine, world.reach, world), world, most));
}

const answers = (part, world) => insideParts(part.name, world.parts).concat(part)
  .some((own) => own.entryPoints.some((item) => item.interface === 'rest') || (own.pages.length > 0 && world.reach.routes.some((route) => route.page && !route.left && route.owner === own)));

function markRows(svg, { changed, signs }) {
  for (const row of nodes(svg, '.frame-row')) {
    const { path } = row.dataset;
    const marked = path.endsWith('/') ? [...changed, ...signs].some((file) => file.startsWith(path)) : changed.has(path) || signs.has(path);
    if (marked) row.firstChild.replaceWith(span('row-sign', '~', { title: 'changed' }));
  }
}

function paintReach(svg, world, chosen) {
  const changed = world.view === 'change';
  if (!changed && !chosen) return;
  let focus = null;
  for (const box of nodes(svg, '.box:not(.path-box, .open-folder, .quiet-box, .dim)')) {
    const part = world.parts.get(box.dataset.part);
    const mine = part && appRoutes(part, world);
    if (!mine || !isFollowed(mine, world.reach) || pick(box, '.address')) continue;
    const own = changed ? box.matches('.m-changed, .m-new') : part === chosen;
    let numbers = routeNumbers(part, world, changed && own);
    if (!own) {
      if (!box.matches('.marked') || !(part.word === 'templates' || answers(part, world))) continue;
      focus ||= routeNumbers(changed ? null : chosen, world, changed);
      numbers = new Map([...numbers].filter(([number]) => focus.has(number)).map(([number, sure]) => [number, sure && focus.get(number)]));
    }
    const { words } = checkList(numbers, mine, world.reach);
    if (words) countBox(box, words);
  }
}

const fileName = (path) => path.split('/').pop();
const fileNames = (paths) => paths.map((path) => {
  const all = path.split('/');
  let at = all.length - 1;
  const isTwice = (end) => paths.some((own) => own !== path && `/${own}`.endsWith(`/${end}`));
  while (at > 0 && isTwice(all.slice(at).join('/'))) at -= 1;
  return all.slice(at).join('/');
});
const holdsNumber = (runs, number) => runs.some((first, at) => at % 2 === 0 && first <= number && number <= runs[at + 1]);
const sureOf = ([sure, unsure], number) => holdsNumber(sure, number) || (holdsNumber(unsure, number) ? false : null);

function wayNames(uses, answer, address) {
  const names = new Map();
  for (const { path, code, name, sure, near } of uses) {
    const own = names.get(name) || { name, sure: false, rank: address.includes(name) ? 1e4 : 0 };
    own.sure ||= sure;
    own.near ||= near;
    own.rank += path === answer.path && code === answer.name ? 1e6 : 1;
    names.set(name, own);
  }
  return [...names.values()].sort((a, b) => b.rank - a.rank || codeOrder(a.name, b.name));
}

function usesOf(number, ways, isSure, told) {
  const uses = { reads: [], writes: [], open: [], calls: [], through: [], gap: [], shows: [], asks: [], once: [], package: [] };
  for (const [path, , functions] of ways) {
    for (const [code, , , items] of functions) {
      for (const [line, kind, name, sure, unsure, near = []] of items) {
        const own = sureOf([sure, unsure], number);
        if (own !== null) uses[kind].push({ path, code, line, name, sure: own && isSure, near: holdsNumber(near, number) });
      }
    }
  }
  const { shows, asks, once, package: packages, ...own } = uses;
  own.gap.push(...once.filter(({ name }) => !told.has(name)));
  for (const { name } of once) told.add(name);
  return { shows, asks, packages, own };
}

const saysNames = ({ names }) => names.map(({ name, sure }) => `${name} ${sure}`).sort().join();
const isBoth = (step, at, all) => ({ ...step, isBoth: ['reads', 'writes'].every((kind) => all.some((own) => own.kind === kind && saysNames(own) === saysNames(step))) });

function wayOf(number, { ways: { ways, routes, joinsOf, code, limits, starts, pieces }, reach, parts }) {
  const { owner, item, page: isPage } = reach.routes[number];
  const app = nearestApp(owner, parts).name;
  const start = starts.get(app);
  const answer = code.get(number) || {};
  const told = new Set();
  const { own: uses, shows, asks, packages } = usesOf(number, ways, true, told);
  const items = (all, from) => Object.entries(all).filter(([, own]) => own.length > 0).map(([kind, own]) => ({ kind, uses: own, answer: from, names: wayNames(own, from, item.label) })).map(start ? isBoth : (own) => own);
  const reached = new Map(reach.files.map(([path, runs]) => [path, sureOf(runs, number)]).filter(([, sure]) => sure !== null));
  const [page] = [...reached.keys()].filter((path) => path.endsWith(`/${item.page}`)).sort((a, b) => reached.get(b) - reached.get(a) || a.length - b.length);
  const shown = page ? [{ path: page, sure: true }] : shows.map(({ name, sure }) => ({ path: name, sure }));
  const pages = shown.map((own) => ({ ...own, line: null, name: item.page || pageName(own.path) }));
  const { leftOut = [], builders = [] } = limits.get(app) || {};
  const asked = [];
  const seen = new Set([number]);
  const follow = (all) => {
    for (const { name, sure, path, line } of [...all].sort((a, b) => b.sure - a.sure)) {
      const to = Number(name);
      if (seen.has(to)) continue;
      seen.add(to);
      const route = reach.routes[to];
      const from = code.get(to) || {};
      const next = usesOf(to, ways, sure, told);
      packages.push(...next.packages);
      const head = { kind: 'asks', to: from.path || routes.get(to)?.path, uses: [route ? { path, line } : from], names: [{ name: route ? route.item.label : from.name, sure }], library: pieces[to - reach.routes.length], route };
      asked.push([head, ...items(next.own, from)]);
      follow(next.asks);
    }
  };
  follow(asks);
  const isHidden = (builders.length > 0 || start) && ![...items(uses, answer), ...asked.flat()].some(({ kind }) => ['reads', 'writes', 'open', 'gap'].includes(kind));
  const none = isHidden && [{ kind: 'none', uses: [] }];
  const steps = [
    ...(start && isPage ? [[{ kind: 'start', text: start, uses: [routes.get(number)] }]] : [
      [{ kind: 'routes', uses: [...joinsOf(number), routes.get(number)] }],
      [{ kind: 'code', uses: answer.path ? [answer] : [] }],
    ]),
    ...items(uses, answer).map((step) => [step]),
    !start && none,
    ...asked,
    start && none,
    !start && [{ kind: 'page', uses: pages, answer, names: item.page && !page ? [{ name: item.page, sure: true }] : wayNames(pages, answer, item.label) }],
  ].filter(Boolean).map((own, at) => ({ items: own, number: at + 1 }));
  return { owner, answer, steps, items: steps.flatMap(({ items: all, number: own }) => all.map((step) => ({ ...step, number: own }))), reached, leftOut, builders, packages: wayNames(packages, answer, '') };
}

const strongNames = (names) => names.map((name, at) => [at === 0 ? '' : at === names.length - 1 ? ' and ' : ', ', element('b', null, breakable(name))]);
const pageName = (path) => path.replace(/^.*?\b(templates|views)\//, '');
const useName = (step, name, world) => (step.kind === 'calls' ? world.parts.get(name).label : name);

const folderOf = (path) => path.slice(0, path.lastIndexOf('/') + 1) || './';

const MANY = 6;

function tableList(names, { uses, answer }, items, world) {
  const { homes: made } = world.ways;
  const written = new Set(items.find(({ kind }) => kind === 'writes')?.names.map(({ name }) => name));
  const tables = new Map();
  for (const { path, name } of uses) {
    const folder = folderOf(path);
    if (!tables.has(folder)) tables.set(folder, new Set());
    tables.get(folder).add(name);
  }
  const homes = [...tables].sort((a, b) => a[1].size - b[1].size || codeOrder(a[0], b[0]));
  const folders = new Map();
  const rank = (name) => (written.has(name) ? 0 : 1);
  for (const name of [...names].sort((a, b) => rank(a) - rank(b))) {
    addTo(folders, made.size > 0 ? made.get(name) || '' : homes.find(([, own]) => own.has(name))[0], name);
  }
  const last = (folder) => folder.split('/').slice(-2).join('/');
  const isAlone = (folder) => [...folders.keys()].filter((other) => last(other) === last(folder)).length === 1;
  const only = made.size > 0 ? folders : tables;
  if (only.size === 1 && (only.has('') || only.has(folderOf(answer.path || '')))) return div(null, strongNames([...folders.values()][0]));
  return ul('way-tables', [...folders].sort(([a], [b]) => !a - !b).map(([folder, own]) => li(null, [
    span('way-names', [nameNode(world, folder, folder ? breakable(isAlone(folder) ? last(folder) : folder) : 'other tables'), ': '], { title: folder }), strongNames(own),
  ])));
}

function nearTables(all, step, items, world) {
  const isNear = (own) => step.names.some(({ name, near }) => near && name === own);
  const [near, far] = halves(all, isNear);
  return near.length > 0 && far.length > 0
    ? [tableList(near, step, items, world), moreRows(`+${plural(far.length, 'more table')}`, tableList(far, step, items, world))]
    : tableList(all, step, items, world);
}

function betweenOf({ answer }, items) {
  const [{ names } = { names: [] }] = items.filter((own) => own.kind === 'through' && own.answer === answer);
  const all = names.map(({ name }) => name.split(' ')).sort((a, b) => a[0] - b[0]).map(([, name]) => name);
  return [...new Set(all)].filter((name) => name !== answer.name && !name.includes('.'));
}

function stepWords(step, { answer: first, builders, items }, world) {
  const { kind, uses, names, answer = first } = step;
  if (kind === 'start') {
    const [before, after] = step.text.split('{}');
    return [before, strongNames([fileName(uses[0].path)]), after];
  }
  if (kind === 'asks') {
    const [{ name, sure }] = names;
    const [can, end] = step.library ? step.library.split(/ ?\{\}/) : step.route ? ['it can ask', '.'] : ['it can run', ' on the server.'];
    const words = [sure ? can.replace('it', 'It') : `Perhaps ${can}`, ' ', strongNames([name]), end];
    return sure ? words : div('perhaps', words);
  }
  if (kind === 'through' || (kind === 'writes' && step.isBoth)) return null;
  if (kind === 'gap') {
    const lines = (all) => all.map(({ name }) => div(null, breakable(name)));
    return firstRows(lines(names), 3, 'more gap');
  }
  if (kind === 'routes') {
    const files = fileNames(uses.map(({ path }) => path));
    const joins = files.length > 4 ? [strongNames(files.slice(0, 1)), ` and ${plural(files.length - 2, 'more file')} join it, `]
      : files.length > 1 && [strongNames(files.slice(0, -1)), files.length > 2 ? ' join it, ' : ' joins it, '];
    return [joins, strongNames(files.slice(-1)), ' sends it to the code.'];
  }
  if (kind === 'code') return answer.name ? [strongNames([answer.name.replace(/ on [A-Z]+$/, '')]), ' answers it.'] : 'The map cannot name the code that answers it.';
  const library = builders[0] && ` This app asks its database with ${builders.join(' and ')}: the map reads only the text of SQL.`;
  const hasTables = items.some((own) => own.kind === 'reads' || own.kind === 'writes');
  if (kind === 'none') return ['The map finds no table. Perhaps it uses some.', library];
  if (kind === 'open') return [`The map cannot name the table of ${plural(uses.length, 'query', 'queries')}. Perhaps it uses ${hasTables ? 'more tables' : 'some'}.`, library];
  if (kind === 'page' && names.length === 0) return 'The map finds no page. It can answer with data, or go to another address.';
  const word = { reads: step.isBoth ? 'read and write' : 'read', writes: 'write', calls: 'call', page: 'show' }[kind];
  const [sure, unsure] = halves(names, (own) => own.sure).map((own) => own.map(({ name }) => useName(step, name, world)));
  const [{ path, code } = {}] = uses;
  const other = kind !== 'page' && uses.every((use) => use.path === path && use.code === code) && (path !== answer.path || code !== answer.name);
  const between = kind === 'calls' ? betweenOf(step, items) : [];
  const by = between.length > 0 && between.length < 4 && [', through ', strongNames(between)];
  const said = (all, end) => ((kind === 'reads' || kind === 'writes') && all.length > MANY ? [plural(all.length, 'table'), '.', nearTables(all, step, items, world)] : [strongNames(all), by || end, '.']);
  return [
    sure.length > 0 && [`It can ${word} `, said(sure, other && `, in ${code}`)],
    unsure.length > 0 && div('perhaps', [`Perhaps it can ${sure.length > 0 ? 'also ' : ''}${word} `, said(unsure)]),
  ];
}

const firstRows = (rows, first, one) => [rows.slice(0, first), rows.length > first && moreRows(`+${plural(rows.length - first, one)}`, rows.slice(first))];

function stepPlaces({ items }, world) {
  const places = new Map();
  const isOne = items.length === 1 && !(items[0].names?.length > 1);
  for (const step of items) {
    for (const { path, line, name } of step.uses) {
      const text = placeText({ path, line });
      if (!places.has(text)) places.set(text, { path, line, names: [] });
      if (line !== null && !isOne && ['reads', 'writes', 'calls'].includes(step.kind)) places.get(text).names.push(useName(step, name, world));
    }
  }
  const [first] = places.values();
  const said = new Set();
  const isNew = new Set([...places.values()].filter(({ names }) => names.filter((name) => !said.has(name) && said.add(name)).length > 0));
  const rows = [...places].sort(([, a], [, b]) => (b === first) - (a === first) || isNew.has(b) - isNew.has(a)).map(([text, place]) => div('way-place', [
    placeNode(world, place),
    span('way-names', ` ${[...new Set(place.names)].join(', ')}`),
  ]));
  return firstRows(rows, 3, 'more place');
}

function passedSection({ items, reached }, world) {
  const named = new Set(items.flatMap(({ uses }) => uses.map(({ path }) => path)));
  const folders = new Map();
  for (const path of reached.keys()) {
    const folder = folderOf(path);
    if (!named.has(path)) addTo(folders, folder, path);
  }
  const all = [...folders].sort((a, b) => b[1].length - a[1].length || codeOrder(a[0], b[0]));
  const rows = all.map(([folder, files]) => moreRows([breakable(folder), span('way-names', ` ${plural(files.length, 'file')}`)],
    files.map((path) => div('way-place', placeNode(world, { path, line: null })))));
  return rows.length > 0 && section('passes', 'Other files that it passes', all.reduce((sum, [, files]) => sum + files.length, 0), firstRows(rows, 5, 'more folder'));
}

const FIRST_PACKAGES = 5;
function packagesLine({ packages }) {
  const said = (own, start) => {
    const names = packages.filter(({ sure }) => sure === own).map(({ name }) => name);
    const more = names.splice(FIRST_PACKAGES);
    return names.length > 0 && div(null, [`${start} uses packages that this way does not follow: `, strongNames(names),
      more.length > 0 ? moreRows(`+${plural(more.length, 'more package')}`, div(null, strongNames(more))) : '.']);
  };
  return packages.length > 0 && div('way-packages', [said(true, 'It also'), said(false, 'Perhaps it also')]);
}

function wayCard(way, title, world) {
  return [
    div('card-head', [
      element('h2', 'card-label', breakable(title)),
      div('card-kind', span('kind', `address of ${nearestApp(way.owner, world.parts).label}`)),
      div('card-buttons', cardButton('Close', false, () => world.close())),
    ]),
    title.includes('…') && noneHere('The map does not know the part of this address that it shows as “…”.'),
    section('way', 'The way of this address', null, [element('ol', 'way-steps', way.steps.map((step) => li('way-step', [
      span('way-number', step.number, UNSAID),
      div(null, [step.items.map((own) => stepWords(own, way, world)).filter(Boolean).map((words) => div('way-words', words)), stepPlaces(step, world)]),
    ]))), packagesLine(way)]),
    passedSection(way, world),
    notKnown('What the map does not follow', way.leftOut),
  ];
}

function tableWords(word, names, room) {
  const text = `${word} ${names.join(', ')}`;
  return names.length > 3 || text.length > room ? `${word} ${plural(names.length, 'table')}` : text;
}

function wayBoxes(svg, way, places, world) {
  const boxes = nodes(svg, '.box:not(.path-box)').map((box) => ({ box, part: world.parts.get(box.dataset.part), steps: new Set(), kinds: new Set(), files: [], names: {}, calls: new Set() })).filter(({ part }) => part);
  const isFrame = ({ box }) => box.matches('.open-folder');
  const holders = boxes.filter(({ part }) => part.role !== 'data' && part.role !== 'outside').sort((a, b) => isFrame(a) - isFrame(b) || pathOf(b.part).length - pathOf(a.part).length);
  const hidden = [];
  const passed = new Set([...way.reached.keys()].map((path) => holders.find(({ part }) => holdsPath(part, world)(path))));
  const hasTables = (part) => part?.role === 'data' && (chooser(part) || places.boxes.some((place) => place.part === part.name && /^\d+( of \d+)? tables?$/m.test(place.text)));
  const asks = places.lines.filter(({ word, quiet, to }) => word && !quiet && hasTables(world.parts.get(to)));
  for (const { kind, uses, number, names = [] } of way.items) {
    const tables = kind === 'reads' || kind === 'writes';
    const add = (own, name) => {
      own.steps.add(number);
      if (tables) (own.names[kind] ||= new Set()).add(name);
    };
    for (const { path, name, joins } of uses) {
      const own = holders.find(({ part }) => holdsPath(part, world)(path));
      if (own && isFrame(own)) hidden.push({ frame: own, path, number });
      else if (own) {
        if (!own.files.includes(path)) own.files.push(path);
        own.kinds.add(joins ? 'joins' : kind);
        if (kind === 'calls') own.calls.add(name);
        add(own, name);
      }
    }
    for (const own of boxes) {
      const is = own.part.name;
      const isOwn = isFrame(own) || pathOf(own.part) === own.part.code.path;
      own.asks ||= asks.some(({ from }) => from === is) && (isOwn ? tables && uses.some(({ path }) => holdsPath(own.part, world)(path)) : passed.has(own));
      for (const { name } of names) if (tables ? (own.asks && !isOwn) || asks.some(({ to }) => to === is) : name === is) add(own, name);
    }
  }
  return { on: boxes.filter(({ steps }) => steps.size > 0), hidden, passed: [...passed].filter((own) => own && !isFrame(own) && !hasFiles(own.part)) };
}

const wayNumbers = (steps) => span('way-number', [...steps].join(' '));

function showsWay(number, open, world) {
  if (!world.levels.has(open) || world.parts.get(open)?.role === 'app') return false;
  const { boxes, rows = [] } = world.levels.get(open);
  const own = boxes.filter((place) => place.look && (place.look !== 'frame' || (place.part === open && rows.some(({ more, part }) => more && part === open))))
    .map(({ part }) => world.parts.get(part)).filter((part) => part && part.role !== 'app');
  const has = (test) => boxes.some(({ part }) => test(part));
  return wayOf(number, world).items.every(({ kind, uses, names }) => uses.every(({ path }) => own.some((part) => holdsPath(part, world)(path)))
    && (kind !== 'calls' || names.every(({ name }) => has((part) => part === name)))
    && (!ASKS.includes(kind) || has((part) => world.parts.get(part)?.role === 'data')));
}

function boxWords({ box, files, names, kinds, asks }, way, title, room) {
  const [file, ...more] = files.map(fileName);
  const sends = ['routes', 'joins', 'start'].some((kind) => kinds.has(kind));
  const isNamed = pick(box, '.label').textContent === file;
  return [
    { keep: 3, text: sends && title },
    { keep: 1, text: kinds.has('code') && way.answer.name },
    { keep: 0, text: !kinds.has('code') && !isNamed && (sends || !asks) && file && `${file}${more.length > 0 ? ` +${more.length}` : ''}` },
    ...Object.entries(names).map(([kind, own]) => ({ keep: 2, text: tableWords(kind, [...own], room) })),
  ].filter(({ text }) => text);
}

function paintBox(own, way, title) {
  const { box, steps, files, kinds } = own;
  const [icon, line, top, label] = ['.item-head .icon, .quiet-box .icon', '.item-line', '.l1', '.l2, .label'].map((cls) => pick(box, cls));
  const room = pick(box, 'foreignObject').width.baseVal.value / 6.7 - 4;
  const words = boxWords(own, way, title, room);
  flag(box, 'on-way');
  if (icon && !top) icon.replaceWith(wayNumbers(steps));
  if (line) {
    pick(line, '.item-text')?.remove();
    if (files.length > 0) line.append(span('item-text', words[0]?.text));
  } else if (top) {
    top.prepend(wayNumbers(steps));
    for (const old of nodes(box, '.summary, .fact-line')) old.remove();
    const rows = div('summary way-lines', words.map(({ text }) => div(null, text)));
    label.after(rows);
    const text = pick(box, '.text');
    const isFull = () => rows.offsetTop + rows.offsetHeight > text.offsetTop + text.offsetHeight;
    const drops = words.map(({ keep: rank }, at) => ({ rank, row: rows.children[at] })).sort((a, b) => b.rank - a.rank);
    while (drops.length > 0 && isFull()) {
      const last = drops.pop();
      if (last.rank === 2 && drops.at(-1)?.rank === 2) drops.at(-1).row.textContent = tableWords('reads and writes', [...new Set(Object.values(own.names).flatMap((names) => [...names]))], room);
      last.row.remove();
    }
  }
  sayBox(box, `, step ${[...steps].join(' and ')} of this address${words[0] ? `: ${words.map(({ text }) => text).join(', ')}` : ''}`);
}

function paintHidden(svg, hidden) {
  const rows = new Map();
  for (const { frame, path, number } of hidden) {
    const row = nodes(svg, '.frame-row').find(({ dataset: { path: own } }) => path === own || (own.endsWith('/') && path.startsWith(own)))
      || pick(svg, `.more-row[data-part="${CSS.escape(frame.part.name)}"]`);
    if (!row) continue;
    if (!rows.has(row)) rows.set(row, { steps: new Set(), paths: new Set(), inside: path.slice(pathOf(frame.part).length + 1) });
    rows.get(row).steps.add(number);
    rows.get(row).paths.add(path);
  }
  for (const [row, { steps, paths, inside }] of rows) {
    const name = inside.length * 7 > row.parentNode.width.baseVal.value - 42 ? fileName(inside) : inside;
    flag(row, 'on-way');
    row.replaceChildren(wayNumbers(steps), span('row-name', `${name}${paths.size > 1 ? ` +${paths.size - 1}` : ''}`, { title: [...paths].join('\n') }));
  }
}

function sharedWay({ path, arrows }, lit) {
  const starts = [...path.matchAll(/M([\d.]+) ([\d.]+)H([\d.]+)/g)].map((found) => found.slice(1).map(Number));
  const lane = starts[0][2];
  const from = starts.filter(([x, y]) => x < lane && lit(x, y));
  const to = arrows.filter(({ x, y }) => lit(x, y));
  if (from.length === 0 || to.length === 0) return null;
  const heights = [...from.map(([, y]) => y), ...to.map(({ y }) => y)];
  return { to, path: [
    ...from.map(([x, y]) => `M${x} ${y}H${lane}`),
    `M${lane} ${Math.min(...heights)}V${Math.max(...heights)}`,
    ...to.map(({ x, y }) => `M${lane} ${y}H${x - 7}`),
  ].join('') };
}

function paintFlow(svg, { boxes: all, request, flow }, says, world) {
  if (!flow) return;
  const node = ({ part }) => pick(svg, `.box:not(.path-box)[data-part="${CSS.escape(part)}"]`);
  const boxes = all.filter(node);
  const at = (x, y) => ({ x: left, y: top, width, height }) => (x === left || x === left + width) && y >= top && y <= top + height;
  const wayIn = request && boxes.filter(({ look }) => look !== 'frame').find(at(request.arrow.x, request.arrow.y));
  if (wayIn) {
    const around = ({ look, x, y, width, height }) => look === 'frame' && wayIn.x >= x && wayIn.x < x + width && wayIn.y >= y && wayIn.y < y + height;
    for (const place of [wayIn, ...boxes.filter(around)]) flag(node(place), 'on-way');
  }
  const strong = boxes.filter((place) => node(place).matches('.on-way'));
  nodes(svg, '.shared').forEach((group, index) => {
    const own = sharedWay(flow.shared[index], (x, y) => strong.some(at(x, y)));
    flag(group, 'off-way', !own);
    if (!own) return;
    put(pick(group, '.path'), 'd', own.path);
    const ends = strong.filter((place) => own.to.some(({ x, y }) => at(x, y)(place))).map(({ part }) => isSureLine(null, part, says, world));
    flag(group, 'approximate', ends.includes(false) && !ends.includes(true));
    nodes(group, '.head').forEach((head, number) => { head.style.display = own.to.includes(flow.shared[index].arrows[number]) ? '' : 'none'; });
  });
}

const waySays = ({ items }) => items.filter(({ kind }) => kind !== 'start').flatMap(({ kind, uses, to, names }) => uses.map(({ path, name, sure }) => ({ kind, path: to || path, name, sure: (kind === 'asks' ? names[0].sure : sure) !== false })));

const ASKS = ['reads', 'writes', 'open'];

function isSureLine(from, to, says, world) {
  const [start, end] = [from, to].map((name) => world.parts.get(name));
  const isStore = end.role === 'data';
  let own = says.filter(({ kind, path, name }) => (end.role === 'outside' ? kind === 'calls' && name === to : isStore ? ASKS.includes(kind) : holdsPath(end, world)(path)));
  const near = own.filter(({ path }) => start && holdsPath(start, world)(path));
  if ((isStore || end.role === 'outside') && near.length > 0) own = near;
  return own.length > 0 ? own.some(({ sure }) => sure) : null;
}

function paintWay(svg, way, title, places, world) {
  svg.drawHidden?.();
  const holds = (name) => holdsPath(world.parts.get(name), world);
  const { on, hidden, passed } = wayBoxes(svg, way, places, world);
  flag(svg, 'follows');
  for (const own of on) paintBox(own, way, title);
  paintHidden(svg, hidden);
  const says = waySays(way);
  paintFlow(svg, places, says, world);
  for (const box of nodes(svg, '.open-folder')) if (way.items.some(({ uses }) => uses.some(({ path }) => holds(box.dataset.part)(path)))) flag(box, 'on-way');
  const frames = new Set(nodes(svg, '.open-folder').map((box) => box.dataset.part));
  const names = new Set(nodes(svg, '.box.on-way').map((box) => box.dataset.part));
  const sends = on.find(({ kinds }) => kinds.has('routes') && kinds.size === 1)?.part.name;
  const target = way.items.find(({ kind, uses }) => (kind === 'code' || kind === 'page') && uses.length > 0);
  const asksFrom = (from, to) => world.parts.get(to).role !== 'data' || says.some(({ kind, path }) => ASKS.includes(kind) && holds(from)(path));
  const lines = nodes(svg, '.line:not(.quiet-line)');
  for (const node of nodes(svg, '.line, .line-word[data-to]')) {
    const { from, to } = node.dataset;
    if (node.matches('.quiet-line') && !on.some(({ part, calls }) => part.name === from && calls.has(to))) continue;
    if (!names.has(from) || !names.has(to) || (from === sends && !(target && holds(to)(target.uses[0].path)))) continue;
    if (frames.has(from) && asksFrom(from, to) === false && lines.some(({ dataset: other }) => other.to === to && names.has(other.from) && asksFrom(other.from, to))) continue;
    flag(node, 'on-way');
    const isSure = node.matches('.line') ? isSureLine(from, to, says, world) : null;
    if (isSure !== null) {
      flag(node, 'approximate', !isSure);
      const said = pick(node, 'title');
      said.textContent = said.textContent.replace(/ — (exact|approximate)/, isSure ? '' : ' — perhaps');
    }
    const saidBy = (name) => Object.keys(on.find(({ part }) => part.name === name)?.names || {});
    const [use, ...other] = node.matches('.line-word') && world.parts.get(to).role === 'data' ? [saidBy(from), saidBy(to)].find((all) => all.length > 0) || [] : [];
    if (!use || other.length > 0) continue;
    const line = pick(svg, `.line[data-from="${CSS.escape(from)}"][data-to="${CSS.escape(to)}"] .path`);
    const { x, width } = node.getBBox();
    node.textContent = use;
    if (x + width <= line.getBBox().x + 2) put(node, 'x', x + width - node.getBBox().width);
  }
  const at = places.request?.arrow;
  const first = at && nodes(svg, '.box:not(.path-box, .on-way)').some((box) => places.boxes.some(({ part, look, x, y, height }) => look !== 'frame' && part === box.dataset.part && x === at.x && at.y >= y && at.y <= y + height));
  if (first) flag(pick(svg, '.request:not(.shared)'), 'off-way');
  const sentBy = way.items.filter(({ kind }) => kind === 'routes').flatMap(({ uses }) => uses.map(({ path }) => path));
  for (const line of nodes(svg, '.request[data-part]')) flag(line, 'off-way', !sentBy.some(holds(line.dataset.part)));
  for (const { box, steps } of passed) {
    if (steps.size > 0) continue;
    flag(box, 'passed');
    sayBox(box, ', which this address passes');
  }
  return { boxes: nodes(svg, '.box.on-way:not(.open-folder), .more-row.on-way'), lines: nodes(svg, '.line.on-way, .line-word.on-way, .request:not(.off-way)') };
}

function partsAbove(part, all) {
  const above = [];
  for (let up = part.parent; up !== null && all.has(up); up = all.get(up).parent) above.unshift(all.get(up));
  return above;
}

function foldWord(rows) {
  const all = (end) => rows.every((row) => end.test(row.word));
  return all(/ file$/) ? 'files' : all(/module$/) ? 'modules' : 'parts';
}

function tablesSection(part, { places }) {
  const lines = places.boxes.find((place) => place.part === part.name)?.aside?.split('\n');
  return lines && section('tables', 'Tables asked from here', lines.length, longList('facts-list', lines.map((line) => li('fact', breakable(line)))));
}

function usedForSection(part, world) {
  const found = new Map(world.relations.filter((r) => r.to === part.name && world.parts.has(r.from)).map((r) => [r.from, r]));
  const users = [...found.keys()].map((name) => world.parts.get(name));
  const holders = new Set(users.flatMap((user) => partsAbove(user, world.parts).map((up) => up.name)));
  const rows = users.filter((user) => !holders.has(user.name));
  const groups = new Map();
  const above = (user) => partsAbove(user, world.parts).filter((up) => !up.folder);
  for (const user of rows) addTo(groups, above(user).map((up) => up.label).join(' › '), user);
  const row = (user) => li('used-row', [
    partLink(user, 'used-part', world.go),
    user.description ? para('doc', withCode(user.description.summary)) : para('no-description', 'no description yet'),
    div('how', withCode(foundWords({ insideCount: 0 }, found.get(user.name)))),
  ]);
  const list = [...groups].sort(([a], [b]) => codeOrder(a, b)).map(([path, group]) => {
    const bare = group.filter((user) => !user.description);
    const fold = bare.length > 1;
    const shown = fold ? group.filter((user) => user.description) : group;
    const more = fold && `${bare.length}${shown.length > 0 ? ' more' : ''} ${foldWord(bare)}${path && ` in \`${path}\``} with no description yet`;
    return li('used-group', [
      path && div('used-path', above(group[0]).map((up) => [actionButton('part-link', up.label, () => world.go(up.name)), ' › '])),
      ul('used-rows', [
        ...shown.sort(byLabel).map(row),
        more && li('used-row used-more', moreRows(withCode(more), bare.map((user) => div(null, partLink(user, 'used-part', world.go))))),
      ]),
    ]);
  });
  return section('used-for', 'Used for', rows.length,
    list.length > 0 ? ul('used-list', list) : noneHere('No part of the code uses it in this map.'));
}

function ownerOf(path, { nodes, paths }, parts) {
  for (const { name, role, code } of parts.values()) if (role !== 'data' && code.path === path && code.line === null) return name;
  for (let up = path; ; up = up.replace(/\/?[^/]*$/, '')) {
    const node = nodes.get(up && paths.get(up));
    const part = node && (node.part || parts.get(node.carries));
    if (part && isCode(part)) return part.name;
    if (up === '') return null;
  }
}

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

function limitSection(limits, world) {
  return limits && section('limits', 'Not looked for here', null, ul('limit-list', limits.map(({ text, places }) => li('limit', [
    span(null, withCode(text)),
    div('places', places.map((place) => placeNode(world, place))),
  ]))));
}

const cardButton = (text, primary, action) => actionButton(primary ? 'card-button primary' : 'card-button', text, (event) => action(event.detail === 0));

function homeOf(part, { paths }) {
  const { path = '', line } = part.code;
  const named = pathOf(part) === '.' ? '' : `${pathOf(part)}/`;
  const own = path.startsWith(named) || part.role !== 'app' ? [named]
    : [...paths.keys()].flatMap((name) => name.split(/^(.*\/|)Cargo.toml$/)[1] ?? []);
  const home = own.filter((folder) => path.startsWith(folder)).sort().at(-1);
  return part.role !== 'outside' && line === null && home !== undefined && { path: home, line };
}

function cardHead(part, removed, box, world) {
  const home = homeOf(part, world);
  const head = div('card-head', [
    element('h2', removed ? 'card-label removed' : 'card-label', part.label),
    div('card-kind', kindAndOutputs(part)),
  ]);
  const words = box && world.view !== 'structure'
    ? nodes(box, '.mark-word, .stale-word') : [];
  if (words.length > 0) {
    const marks = [...box.classList].filter((cls) => /^(m|i)-/.test(cls)).join(' ');
    append(head, div(`card-marks ${marks}`, words.map((word) => span(word.className, word.dataset.word || word.textContent))));
  }
  const outside = box?.matches('.outside');
  const inside = box && !outside && !box.matches('.open-part') && !removed
    ? insideOf(world.levels.get(part.name), world.view === 'change') : 0;
  const { path } = part.code;
  return append(head, div('card-buttons', [
    inside > 0 && cardButton(`Open · ${plural(inside, 'part')} inside`, true, (keyboard) => world.open(part.name, keyboard)),
    outside && cardButton('Go to this part', true, () => world.show(part.name)),
    !removed && (home || path) && openNode(world, home || part.code, home ? 'Open the folder on GitHub' : `Read the file${world.read ? '' : ' on GitHub'}`, 'card-button'),
    cardButton('Close', false, () => world.close()),
  ]));
}

const changeOf = (part, world) => world.view === 'change' && world.change?.part(part.name);

const itemLines = (items) => items.map((item) => div(null, coded(item)));

function changedFiles(part, world) {
  const { files } = changeOf(part, world) || {};
  const rows = files && files.map((path) => div(null, nameNode(world, path)));
  return files && li('fact', [`${plural(files.length, 'file')} changed:`, rows.slice(0, 5), rows.length > 5 && moreRows(`+${rows.length - 5} more`, rows.slice(5))]);
}

function aboutSection(part, removed, world) {
  const code = (value, { name }) => {
    if (name === 'shown-at') return itemLines(value.split(', '));
    if (name === 'folders') return value.split(', ').map((own, at) => [at > 0 && ', ', nameNode(world, `${pathOf(part)}/${own}/`, own)]);
    const [, before, file] = (name === 'package' ? /^(.* in )(\S+)$/ : /file$|^(schema|defined-in|default-of)$/.test(name) ? /^()(.+)$/ : /$^/).exec(value) || [];
    return coded(file ? [before, nameNode(world, file)] : value);
  };
  const facts = part.facts.length > 0 && ul('facts-list', [changedFiles(part, world), ...storeFacts(part).map(([word, value], at) => li('fact', [`${word} `, code(value, part.facts[at])]))]);
  const text = part.description;
  const bare = !isCode(part) || hasFacts(part);
  if (bare && !text) return section('about', 'Facts', null, world.edit(part, facts || noneHere('None.')));
  let content = [para('no-description', 'No description yet.'),
    para('agent-will', 'Your agent will describe this part the next time it changes it.')];
  if (text) {
    const { descriptionFile: own, manifestDescription: manifest, docComment: doc } = text;
    const texts = [[own, 'the description file'], [manifest, manifest?.file], [doc, 'the doc comment']].filter(([block]) => block);
    const named = texts.length > 1 || (!own && part.outputs.length > 0);
    content = texts.map(([block, from]) => div('text-block', [
      named && div('text-from', `From ${from}`), docText(block.text), block === own && writtenLine(own, world.links)]));
  }
  const ageLine = (age) => para(changeOf(part, world)?.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age), age.commit ? { title: age.commit } : null);
  const age = world.ages.get(part.name);
  if (text && !removed) content.push(age ? ageLine(age) : globalThis.ikaritaAge?.(part, world.ages, ageLine));
  const quiet = !removed && leftOutLine(world.leftOut.get(part.name) || []);
  return section('about', 'What it does', null, [
    removed ? content : world.edit(part, content),
    facts,
    quiet && para('left-out', quiet),
    removed && para('removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`),
  ]);
}

function cardSections(part, removed, world) {
  if (part.quiet) return div('card-columns', div('column-a', quietSections(part, world)));
  const unknown = !hasFiles(part) && NOT_KNOWN[part.role];
  const left = [
    !removed && [
      reachSection(part, world), routesSection(part, world), filesSection(part, world),
      part.role === 'data' && tablesSection(part, world),
      (part.role === 'outside' || part.role === 'data') && usedForSection(part, world),
    ],
    part.folder ? insideSection(part, world) : aboutSection(part, removed, world),
    unknown && notKnown('Not known from the code', hasFact(part, 'host') ? [...unknown, NOT_KNOWN_HOST] : unknown),
    part.tags.length > 0 && section('tags', 'Tags', null, div('tag-list', part.tags.map((tag) => span('tag', tag)))),
    !removed && entrySection(part, world),
    section('code', 'Code', null, [
      div(null, placeNode(world, [part.role !== 'app' && homeOf(part, world)].find((home) => home?.path) || part.code, removed)),
      para('stable-name', [part.folder ? 'Name: ' : 'Stable name: ', coded(part.name)]),
    ]),
    !removed && limitSection(world.limits.get(part.name), world),
  ];
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world);
  return div('card-columns', [div('column-a', left), div('column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';
const FOLD = 'M3 12.5h10';
const UNFOLD = 'M4 6l4 4 4-4';

function iconButton(className, act) {
  const icon = svgNode('path');
  const button = actionButton(className, svgNode('svg', { width: 16, height: 16, ...UNSAID }, icon), act);
  return [button, (words, path) => {
    put(button, 'aria-label', words);
    button.title = words;
    put(icon, 'd', path);
  }];
}

function makeCard(stage, covered, onSize, onFold) {
  const [size, saySize] = iconButton('card-size', () => {
    setLarge(!large());
    onSize(large());
  });
  const [fold, sayFold] = iconButton('card-size card-fold', () => {
    setFolded(!folded());
    onFold(folded());
  });
  const content = div('card-content');
  const body = div('card-body', content);
  const card = element('section', 'card', [fold, size, body], { role: 'region' });
  card.hidden = true;
  stage.append(card);
  let shown = null;
  let top = 0;
  const folded = () => card.matches('.folded');
  const large = () => !card.hidden && card.matches('.large');
  function setLarge(on) {
    flag(card, 'large', on);
    for (const node of covered) node.inert = on;
    saySize(on ? 'Make the card smaller' : 'Make the card larger', on ? SMALLER : LARGER);
  }
  function setFolded(on) {
    if (on) top = body.scrollTop;
    flag(card, 'folded', on);
    put(fold, 'aria-expanded', !on);
    sayFold(on ? 'Show the card' : 'Fold the card', on ? UNFOLD : FOLD);
    if (top) body.scrollTop = top;
  }
  const below = () => !large() && !folded() && card.offsetTop > stage.clientHeight / 4;
  setLarge(false);
  setFolded(false);
  function fill(key, label, nodes) {
    card.hidden = false;
    flag(card, 'of-way', false);
    put(card, 'aria-label', label);
    content.replaceChildren();
    append(content, nodes);
    if (shown !== key) body.scrollTop = top = 0;
    shown = key;
  }
  return {
    show(part, removed, box, world) {
      if (part === null) {
        card.hidden = true;
        setLarge(false);
        setFolded(false);
        shown = null;
        return;
      }
      fill(part.name, `Card of ${part.label}`, [cardHead(part, removed, box, world), cardSections(part, removed, world)]);
    },
    showWay(way, title, world, focus) {
      setLarge(false);
      fill(way, `Card of the address ${title}`, wayCard(way, title, world));
      flag(card, 'of-way');
      if (focus) pick(content, '.card-button').focus();
    },
    fill(key, label, nodes) {
      if (shown !== key) setFolded(false);
      fill(key, label, nodes);
    },
    isLarge: large,
    makeSmall() {
      setLarge(false);
      onSize(false);
    },
    room: () => (card.hidden || large() || folded() || below() ? 0 : stage.clientWidth - card.offsetLeft),
    height: () => (below() ? card.offsetTop : Infinity),
  };
}

function startShare(button, tip, position, mode) {
  let timer = null;
  const show = (lines) => {
    tip.replaceChildren(...lines);
    tip.hidden = false;
    clearTimeout(timer);
    timer = setTimeout(() => { tip.hidden = true; }, 6000);
  };
  on(button, 'click', () => {
    const copied = fullAddress(position());
    const who = mode === 'shared'
      ? ' Each person who has this link can open the map.'
      : ' Each person who can open this page opens it at this position.';
    const done = [strong('Link copied.'), who];
    const failed = [div(null, 'The browser did not copy the link. Copy it from here.'), element('code', 'tip-command', copied)];
    const written = navigator.clipboard ? navigator.clipboard.writeText(copied) : Promise.reject();
    written.then(() => show(done), () => show(failed));
  });
}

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

function keyOfAddress() {
  const text = addressText();
  if (text === null) return null;
  const item = text.split('&').find((part) => part.startsWith('k='));
  return item === undefined ? null : item.slice(2);
}

class ShareStop extends Error {}
function stopWith(name, date) {
  const error = new ShareStop(name);
  error.date = date;
  return error;
}

async function stoppedDate(response) {
  try {
    const body = await response.json();
    const expires = body && body.error && body.error.expires;
    return typeof expires === 'string' && /^\d{4}-\d{2}-\d{2}T/.test(expires) ? expires.slice(0, 10) : null;
  } catch {
    return null;
  }
}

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
  } catch {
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
  } catch {
    throw stopWith('no-network');
  }
  let data;
  try {
    const plain = await unlock(locked, key);
    data = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(plain));
  } catch {
    throw stopWith('wrong-key');
  }
  if (!knownSnapshot(data)) throw stopWith('unknown-format');
  data.mode = 'shared';
  data.stops = response.headers.get('ikarita-Expires');
  return { data, keyText };
}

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
  addressKey = `k=${loaded.keyText}`;
  startMap(loaded.data);
}

function startMap(data) {
  const models = treeModels(data);
  const home = [firstLevel(data)];
  nameFrames(data.folders, home, models.plain);
  const held = new Map(data.folders.flatMap((folder) => folder.items.map((item) => [item, folder.name])));
  for (const { open, change, boxes } of data.levels) for (const place of open?.startsWith('dir:') ? change?.boxes || boxes : []) {
    if (place.removed && place.band === 'code' && !held.has(place.part)) held.set(place.part, open);
  }
  const lift = (part) => [part.name, held.has(part.name) ? { ...part, parent: held.get(part.name) } : part];
  const folders = data.folders.map((folder) => folderPart(folder.name, folder.label, folder.holder, folder.path, { folder }));
  const quiet = new Map(quietParts(home, models.plain));
  const parts = new Map([...data.now.parts.map(lift), ...quiet, ...folders]);
  const change = readChange(data);
  const removed = new Map((change?.removedParts || []).map(lift));
  const counts = new Map(data.change ? data.change.folders.map((item) => [item.folder, item]) : []);
  const drawn = new Map([...parts, ...removed]);
  later = () => readRest(data, models.plain, [quiet, parts, drawn]);
  const pictures = makePictures(data.levels);
  const levels = { has: pictures.has, get: (open) => pictures.of(open, state.view, state.sel) };
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const closeLegend = () => legend.hidden || legendButton.click();
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'facts', 'size', 'legend'].map(byId), cardSized, (folded) => {
    camera.keepRoom();
    if (!folded) showSelectedBox();
  });
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null, commit: null, follow: null };
  const top = pictures.of(data.homeOpen).path[1] ? null : data.homeOpen;
  const inChange = () => state.view === 'change';
  const address = (more) => canonical({ ...state, follow: state.follow === null ? null : world.reach.routes[state.follow].item.label, ...more }, data.homeOpen);
  let [impact, list, hovered, clicked, pendingFit, notices] = [null, null, null, null, false, []];

  const levelOf = (open) => levels.get(open ?? top);
  function removedPlace(name) {
    let part = removed.get(name);
    while (removed.has(part.parent)) part = removed.get(part.parent);
    return { open: levelOf(part.parent) ? part.parent : null, box: part.name };
  }
  const map = {
    homeOpen: data.homeOpen,
    top,
    hasCommits: data.served,
    isPart: (name) => parts.has(name),
    isRemoved: (name) => removed.has(name),
    hasLevel: (name) => levels.has(name),
    levelOf: (name) => parts.get(name).parent,
    routeOf(label, open) {
      const found = world.reach.routes.filter(({ item, number }) => item.label === label && world.ways.routes.has(number))
        .map(({ number }) => ({ follow: number, open: wayHome(number, open) }));
      return found.find((item) => item.open === open) || found[0];
    },
    removedPlace,
    inFolder: (open, name) => held.has(name) && name !== open && isIn(drawn, name, open),
    onLevel: (open, name, view) => Boolean(levelOf(open)) && (name === open
      || hasPlace(quietPlaces(levelOf(open), models.plain), name)
      || hasPlace(pictures.of(open ?? top, view, name).boxes, name)),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, legendButton, data, state.view, levelOf(state.open), state.follow !== null);
  }

  const treeMark = (name) => state.view !== 'structure' && markInTree(name, state.view, change, removed, impact);

  const focusBox = (name) => boxesOf(svg, name)[0]?.focus();
  const select = (name) => go({ ...state, sel: name });
  const through = (name) => onlyFolder(name, levels, parts);
  function openLevel(name, keyboard, exact) {
    if (!levelOf(name)) return;
    let open = name;
    while (!exact && through(open) !== null) open = through(open);
    go({ ...state, open, sel: null }, { clicked: name });
    if (keyboard) focusBox(open);
  }
  function boxAbove() {
    if (clicked !== null) return clicked;
    let box = state.open;
    const parent = () => (parts.get(box) || { parent: null }).parent;
    while (parent() !== null && parent() !== data.homeOpen && through(parent()) === box) box = parent();
    return box;
  }
  function showPart(name) {
    const places = levelOf(state.open);
    const shown = [...places.boxes, ...quietPlaces(places, models.plain)];
    if (name === state.open || shown.some((place) => place.part === name && (place.look || !place.band))) select(name);
    else if (removed.has(name)) go({ ...state, open: removedPlace(name).open, sel: removedPlace(name).box });
    else go({ ...state, open: parts.get(name).parent, sel: name });
  }
  const appOf = (number) => pictureOfAddress(world.reach.routes[number], parts, levels) || data.homeOpen;
  const wayHome = (number, open) => (showsWay(number, open, world) ? open : appOf(number));
  function showAll(folder) {
    pictures.showAll(state.open);
    drawMap(false);
    go({ ...state }, { replace: true });
    fit();
    focusBox(folder);
  }
  const levelOne = () => go({ ...state, open: null, sel: null });

  const limits = once(() => limitsOf(data.now.notLookedFor, models.plain, parts));
  const reach = once(() => readReach(data, parts, models.change));
  const world = {
    get view() { return state.view; }, get commit() { return state.commit; }, get places() { return levelOf(state.open); },
    nodes: models.plain.nodes, paths: models.plain.paths,
    parts, removed, levels, change, links, top, relations: data.now.relations, compared: data.compared,
    ages: new Map(data.ages.map((age) => [age.part, age])),
    get reach() { return reach(); },
    ways: readWays(data),
    get limits() { return limits(); },
    leftOut: (data.now.leftOut || []).reduce((all, item) => addTo(all, item.app, item), new Map()),
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
    follow: (number, keyboard) => go({ ...(inChange() && state.commit ? state : { view: 'structure' }), open: wayHome(number, state.open), sel: null }, { follow: number, keyboard }),
  };
  world.edit = (part, texts) => texts;
  const why = atServer?.({ data, svg, world, models, parts, state, go, drawMap });
  const tree = makeTree(byId('aside'), {
    models, top, home: data.homeOpen, read: world.read, links, removed, open: openLevel, markOf: treeMark,
    isBox: (key) => quiet.has(key) || (levels.has(key) && key.startsWith('dir:')),
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), inChange()) > 0,
    light: (name, on) => {
      lightPart(svg, name, on, impact);
      hovered = on ? name : null;
    },
  });
  const pathActions = { go: (name, keyboard) => (name === null ? levelOne() : openLevel(name, keyboard, true)), keep: () => select(null) };

  function drawMap(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement?.closest?.('.box');
    const texts = level.path.map((item) => pathLabel(item, drawn, data.repository));
    drawLevel(svg, { level, model: models.plain, parts: drawn, levels, relations: data.now.relations, view: state.view, counts, texts, open: openLevel, go: pathActions.go,
      routes: world.ways.limits.has(state.open) && (() => select(state.open)),
      unfold: (name) => (pictures.opensAll(state.open, name) ? showAll : level.flow ? tree.unfold : openLevel)(name) }, entering);
    document.title = `ikarita — ${texts.join(' › ')}`;
    const hidden = level.flow && drawn.get(state.sel)?.parent === state.open;
    if (state.sel !== null && !hidden && boxesOf(svg, state.sel).length === 0) state.sel = null;
    const isOne = inChange() && (state.follow !== null || why?.paint());
    if (inChange() && !isOne) {
      const marks = changeMarks(change, level, parts, levels);
      for (const { part } of quietPlaces(level, models.plain)) marks.boxes.set(part, quietMark(models.plain.nodes.get(part), models.plain.nodes));
      paintChange(svg, marks, level.frame, drawn, data.now.relations);
      markRows(svg, world.reach);
    }
    if (inChange() && !isOne) paintReach(svg, world, null);
    drawFacts();
    showLegendFor();
    camera.setPicture(...bareHome(svg, level));
    if (focused) focusBox(focused.dataset.part);
  }

  function drawFacts() {
    showFacts(byId('facts'), levelOf(state.open), [legendButton], (state.open === top && data.now.notRead) || [], parts);
  }

  function showSelectedBox() {
    const box = state.sel === null || card.isLarge() ? null : boxesOf(svg, state.sel)[0];
    if (box) revealBox(stage, box, camera, card);
  }
  function fit() {
    pendingFit = card.isLarge();
    if (pendingFit) return;
    camera.fit(showSelectedBox);
  }
  function cardSized(large) {
    if (large) closeLegend();
    else if (pendingFit) fit();
    else showSelectedBox();
  }

  function go(next, how = {}) {
    if (!how.first) finish();
    next.open ??= top;
    const follow = how.follow ?? (how.redraw ? state.follow : null);
    const commit = next.commit ?? null;
    let other = how.redraw || follow !== state.follow || commit !== state.commit;
    const level = next.open !== state.open || how.first;
    const view = next.view !== state.view;
    const chosen = next.sel !== state.sel;
    const drawnPlaces = level ? null : levelOf(state.open);
    const before = how.first || !(level || view) ? null : motionBefore(svg);
    Object.assign(state, next, { commit, follow });
    other ||= !level && !view && levelOf(state.open) !== drawnPlaces;
    if (level) clicked = how.clicked || null;
    if (!how.redraw) world.read?.(null);
    if (level || view || other) drawMap(level && !how.first);
    showTabs(state.view);
    const reasons = follow === null && inChange() && why?.ready();
    camera.setBeside(reasons);
    if (follow === null) {
      list.hold(reasons);
      camera.setWay(null);
    }
    impact = state.view === 'impact' && state.sel !== null ? impactMarks(levelOf(state.open), state.sel, drawn) : null;
    if (state.view === 'impact') {
      paintImpact(svg, impact);
      paintReach(svg, world, drawn.get(state.sel));
    }
    showSelection(svg, state.sel, state.view !== 'impact');
    lightPart(svg, hovered, hovered !== null, impact);
    notices = (how.redraw ? notices : []).concat(how.notices || []);
    showNote(note, data, change, state, notices, impact, state.sel === null ? '' : drawn.get(state.sel).label, impact && drawn.get(state.sel)?.quiet && routeCount(drawn.get(state.sel).quiet, world));
    tree.show({ ...state });
    showPath(byId('path'), data, parts, state.open, top, pathActions, level && !how.first);
    if (follow !== null) showWay(how.keyboard);
    else if (reasons && state.sel === null) why.show(card);
    else card.show(state.sel === null ? null : drawn.get(state.sel), removed.has(state.sel), boxesOf(svg, state.sel)[0], world);
    if (level && !how.first) byId('live').textContent = levelWords(data, parts, levelOf(state.open), state.open);
    if (level || other || (view && camera.isAutomatic()) || camera.roomChanged()) fit();
    else if (chosen) camera.follow(), showSelectedBox();
    writeAddress(address(), !how.replace && (level || view || other));
    if (view && !level) motionAfter(svg, before);
  }

  function showWay(keyboard) {
    const way = wayOf(state.follow, world);
    const title = routeTitle(state.follow, world);
    const lit = paintWay(svg, way, title, levelOf(state.open), world);
    list.hold(true);
    camera.setWay({ ...lit, height: card.height });
    card.showWay(way, title, world, keyboard);
    why?.follow(state.follow, way);
    byId('live').textContent = `Follows ${title}: ${plural(way.steps.length, 'step')}`;
  }

  function readAddress(first) {
    const text = addressText();
    if (!first && text === address()) return;
    const start = text ?? (data.mode === 'shared' ? '' : data.start);
    if (start) finish();
    const { position, notices } = resolvePosition(readText(start), map);
    go({ view: position.view, open: position.open, sel: position.sel, commit: position.commit }, { notices, replace: true, first, follow: position.follow });
  }

  function escape() {
    if (!legend.hidden) closeLegend();
    else if (card.isLarge()) card.makeSmall();
    else if (state.sel !== null || state.follow !== null) select(null);
    else if (inChange() && state.commit !== null) why.choose(null);
    else if (state.open !== top) {
      const before = boxAbove();
      const parent = parts.get(before)?.parent ?? null;
      go({ ...state, open: levelOf(parent) ? parent : null, sel: null });
      focusBox(before);
    } else if (camera.isActive()) camera.release();
  }

  const toggle = (box) => select(state.sel === box.dataset.part ? null : box.dataset.part);
  let first = null;
  on(svg, 'click', (event) => event.target.closest(PRESSED) && closeLegend(), true);
  on(svg, 'click', (event) => {
    const box = event.target.closest('.box');
    if (event.detail === 2 && first) return openLevel(first);
    if ((first = box?.dataset.part)) toggle(box);
  });
  on(svg, 'keydown', (event) => {
    const box = event.target.closest('.box');
    if (box && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggle(box);
    }
  });
  const light = (on) => (event) => {
    const box = event.target.closest?.('.box');
    if (box && !(event.relatedTarget && box.contains(event.relatedTarget))) {
      lightPart(svg, box.dataset.part, on, impact);
      tree.markFromMap(box.dataset.part, on);
      hovered = on ? box.dataset.part : null;
      if (on && event.type === 'focusin' && box.matches(':focus-visible')) revealBox(stage, box, camera, card);
    }
  };
  onHover(svg, light);
  followDrag(svg, camera, () => {
    closeLegend();
    select(null);
  });
  on(document, 'keydown', (event) => {
    if (event.key === 'Escape' && !event.defaultPrevented) escape();
  });
  on(byId('home'), 'click', (event) => {
    event.preventDefault();
    go({ view: 'structure', open: data.homeOpen, sel: null });
  });
  for (const [id, act] of Object.entries({ smaller: () => camera.scaleAtCentre(0.8), larger: () => camera.scaleAtCentre(1.25), fit })) on(byId(id), 'click', act);
  on(window, 'resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  for (const type of ['popstate', 'hashchange']) on(window, type, () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  list = startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  startShare(byId('share'), byId('tip'), () => address({ commit: null }), data.mode);
  svg.hidden = byId('size').hidden = false;
  readAddress(true);
  globalThis.ikaritaNarrow?.({ camera, state, fit, parts });
  requestAnimationFrame(() => setTimeout(finish));
}

startGround();
startPage();
})();
