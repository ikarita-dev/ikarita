// The words of the page (02a, 02b, 12b, 12e) for the machine values of
// the map data. The word of a part is in the map data (D204).

const OUTPUT_WORDS = { worker: 'Worker', 'desktop-app': 'desktop app' };

// Why files of an App are not on the map (19b, D203): one file, more.
const LEFT_OUT_WORDS = { stories: ['story', 'stories'], types: ['file of types', 'files of types'] };

// The quiet line of an App (D203): `Not on the map: 50 tests, 4 helpers.`
function leftOutLine(items) {
  const words = items.map((item) => {
    // `tests` is `1 test`, and `built` is `1 built file`.
    return plural(item.files, ...(LEFT_OUT_WORDS[item.reason] || [item.reason.endsWith('s') ? item.reason.slice(0, -1) : `${item.reason} file`]));
  });
  return words.length > 0 ? `Not on the map: ${words.join(', ')}.` : null;
}

// The interface types of the entry points, in the order of their badges.
const INTERFACE_BADGES = ['REST', 'MCP', 'UTCP', 'CLI', 'Worker', 'Desktop'];

// A fact whose word is its name, as `queue`, has no entry (D317).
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
  'use-line': '`use` line',
  path: 'path in the code',
  'runs-route': 'a route runs it',
  'shows-page': 'shows a page',
};

// An app, or a part inside an app. The other roles show facts in place of
// a description (02a).
// The words of a name of the map data that says itself what it is: `queue-name`.
const spaced = (name) => name.replaceAll('-', ' ');

const isCode = (part) => part.role === 'app' || part.role === 'inside';

// The fact with this name, else nothing.
const hasFact = (part, name) => part.facts.find((fact) => fact.name === name);

// A folder of files: its facts take the place of a description (D503).
const hasFiles = (part) => hasFact(part, 'files');

// The path in the name of a folder.
const pathOf = (part) => part.name.replace(/.*?:/, '');

// Folders of files and routes need no description: they have facts.
const hasFacts = (part) => hasFiles(part) || hasFact(part, 'urls');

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
  const words = INTERFACE_BADGES.filter((word) => found.has(word.toLowerCase()) && !said.has(word.toLowerCase()));
  if (part.pages.length > 0) words.push('Page');
  return words;
}

// `12 .svg` stays on one line.
const storeFacts = (part) => part.facts.map(({ name, value }) => [FACT_WORDS[name] || spaced(name), name === 'files' ? value.replace(/(\d) /g, '$1\u00a0') : value]);

// How a line was found (12e): each word of `found` of `direct` (14a, or
// null) once, then the parts inside, with what these read.
function foundWords(line, direct, reads = []) {
  const words = [];
  for (const item of [...(direct ? direct.found : []), ...reads]) {
    // These name their item (19d: "serves `web/dist`"; 21d: "runs
    // `scheduled`"; 22d: "address `api.nasa.gov`"); an association
    // only its call, on one line (D444).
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
