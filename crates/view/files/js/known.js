// What the first picture reads from the snapshot: the change, the ways of the
// addresses, and the links to the code.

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

// Each number of a list of runs: the first and the last one of each run.
function eachNumber(runs, act) {
  for (let at = 0; at < runs.length; at += 2) for (let number = runs[at]; number <= runs[at + 1]; number += 1) act(number);
}

const NO_ADDRESSES = 'The map does not know the addresses for this framework yet.';

// By the number of a route: `routes` the line that has it, `joins` the files
// whose routers it passes before, `code` the function that answers it.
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

const codeLink = (text, attributes, look = 'place link') => element('a', look, text, { ...attributes, target: '_blank', rel: 'noopener noreferrer' });

const isFolder = (path) => /^$|\/$/.test(path);

// The address of that exact place, or null; `before` has no test of
// `notCommitted` (D146). A folder ends with `/` (28a), and '' is the
// folder of the repository.
function codeHref(links, { path, line }, before) {
  const base = before ? links.before : links.now;
  // A browser resolves `..`: the link would go to another repository.
  if (!base || /(^|\/)\.\.?(\/|$)/.test(path) || (!before && links.notCommitted.has(path))) return null;
  return `${isFolder(path) ? base.replace('/blob/', '/tree/') : base}${path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/')}${line === null ? '' : `#L${line}`}`;
}

// The sign of a file that opens on GitHub and not in the map.
const outSign = () => span('out', '↗', { role: 'img', 'aria-label': 'Opens on GitHub in a new tab' });
