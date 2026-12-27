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
    ['line quiet', 'a relation that did not change: quieter, or hidden in a picture with many lines'],
  ],
  impact: [
    ['box i-usedby direct', '▲ used by, direct: it uses the selected part'],
    ['box i-usedby indirect', '▲ used by, indirect: through other parts. Point at it to see the way.'],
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
  put(node, 'aria-hidden', 'true');
  if (classes === 'line m-new') append(node, element('span', 'sign-sample', '+'));
  if (classes === 'line m-removed') append(node, element('span', 'sign-sample', '−'));
  return node;
}

// The words of a part with no description, when the map has one (D184).
function noDescriptionEntry(data) {
  const code = data.now.parts.filter((part) => isCode(part) && !hasFiles(part));
  const n = code.filter((part) => !part.description).length;
  if (n === 0) return [];
  return [['none', `The part has no description. This map has ${n} of ${plural(code.length, 'part')} with no description.`]];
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
const VERSION_LINE = 'Version: {{NAME}} {{VERSION}}';

// The version of an older committed map: a `<meta>` of the pages of
// `open` only, never in a share (D497).
function olderMap() {
  const meta = pick(document, 'meta[name="{{NAME}}-map-older"]');
  return meta?.content;
}

// The lines of a followed address say what its card says (35a).
const WAY_ENTRIES = [
  ['line', 'A step of this address uses this line.'],
  ['line dashed', 'Each step that uses this line says `Perhaps` in the card.'],
];

// For the view and the picture (20b), and for the way of an address. The head
// with `Close` stays over the list when it scrolls.
function showLegend(node, button, data, view, places, follows) {
  const has = (test) => places.boxes.some(test);
  const entries = [].concat(
    places.contains ? FRAME_ENTRIES : [],
    has((place) => place.part.startsWith('dir:') && place.look !== 'frame') ? [FOLDER_ENTRY] : [],
    places.open && has((place) => place.band.endsWith('level')) ? [OUTSIDE_ENTRY] : [],
    follows && view === 'structure' ? [] : VIEW_ENTRIES[view], follows ? WAY_ENTRIES : [], roleEntries(data), noDescriptionEntry(data),
  );
  node.replaceChildren(
    element('div', 'legend-head', [element('h2', 'legend-heading', 'Marks in this view'), cardButton('Close', false, () => {
      button.focus();
      button.click();
    })]),
    element('ul', 'legend-entries', entries.map(([classes, words]) => element('li',
      classes === 'stale' || classes === 'none' ? 'word-entry' : null,
      [sample(classes), element('span', 'words', withCode(words))]))),
    element('p', 'legend-version', VERSION_LINE),
    olderMap() ? element('p', 'legend-older', withCode(`The map files in \`docs/{{NAME}}/\` were made by {{NAME}} ${olderMap()}. Run \`{{NAME}} map\` or commit to update them.`)) : '',
  );
}
