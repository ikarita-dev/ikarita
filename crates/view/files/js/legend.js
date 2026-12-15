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
