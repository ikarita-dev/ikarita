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
