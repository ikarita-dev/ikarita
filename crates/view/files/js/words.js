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
