// The words of the page (02a, 02b, 12b, 12e): the machine values of the
// map data become words only in the views. The word of a part is in the
// map data (`word`): its reader gives it (D204).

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
  'package-dependency': 'package dependency',
  import: 'import',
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

// The badges of a code part: one for each interface type of its entry
// points, in their order, then `Page` when it has pages (D33, D111). A
// badge that line 1 already says is left out: a `Worker` with the chip
// `Worker` has no badge `Worker` (D242, D268).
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

// How a line was found (12e): the words of the items of `found` of
// `direct`, each word one time, then the relations of parts inside.
// `direct` is the relation of `now.relations` that the line points to by
// its index (14a), or null.
function foundWords(line, direct) {
  const words = [];
  for (const item of direct ? direct.found : []) {
    // A binding and a served folder name their item (19d: "serves `web/dist`").
    const named = { binding: 'binding', 'served-folder': 'serves', 'served-folder-above': 'serves' }[item.fact];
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
