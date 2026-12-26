// The box of a part (12b): its group, shape, text and title.

// Hidden with no mark: first on line 1, or under the description
// ("description not updated") (12c).
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// A label wider than its box has two lines, and the description one
// (D432): 8.4 px for each character, more than the 8.1 px of the font,
// so a label never gets cut.
const LABEL_CHAR = 8.4;

// The two lines of a long label: a break only after `_`, `-`, `/` or a
// space, or before the last `.`; a line that is still too long ends with
// `…` (D450).
function labelLines(label, room) {
  const pieces = label.split(/(?<=[_\-/ ])|(?=\.[^.]*$)/);
  let one = pieces.shift();
  while (pieces.length > 0 && (one + pieces[0]).length * LABEL_CHAR <= room) one += pieces.shift();
  return [one, pieces.join('')].map((line) => element('span', null, line));
}

// The kind word and chips, the label, the description or the facts, and
// the badges.
function levelText(part, ending, width, readers) {
  const wraps = part.label.length * LABEL_CHAR > width - 22;
  // The way in says in the green mark that a click shows its routes (33a).
  const [urls, most] = part.facts.find((fact) => fact.name === 'urls')?.value.split(/, (.*)/s) || [];
  const words = urls ? most?.replace('of them ', '') : part.line || part.description?.summary;
  const facts = !isCode(part) || hasFacts(part);
  return [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', wraps ? 'label wraps' : 'label', wraps ? labelLines(part.label, width - 22) : part.label),
    element('div', words || facts ? 'summary' : 'summary none',
      words ? withCode(words) : urls ? null : facts ? boxFacts(part, width, wraps ? 1 : 2, readers) : 'no description yet'),
    markWord('stale-word'),
    isCode(part) && element('div', 'l4', [
      element('span', 'badges', badgeWords(part).map((word) => element('span', 'badge', word))),
      urls && element('span', 'inside', [plural(Number(urls), 'URL'), element('span', 'sign', '›')]),
      ending,
    ]),
  ];
}

// One package (D438), or the first fact of a data store or a folder, with
// no word when it does not fit (D442), or each fact. An outside service has
// 17 px padding on each side.
function boxFacts(part, width, lines, readers) {
  const room = width - (part.role === 'outside' ? 34 : 22);
  const chosen = part.chosen && chooser(part);
  if (chosen) return ['chosen in ', element('code', null, chosen)];
  const words = packageWords(part, room, lines, readers);
  if (words) return words;
  const facts = storeFacts(part);
  if ((part.role === 'data' || hasFiles(part)) && facts.length > 0) {
    let [word, value] = facts[0];
    // Two groups of files; the card has all (D503).
    const [one, two, ...rest] = value.split(', ');
    if (hasFiles(part) && rest.length > 0) value = `${one}, ${two}, ${rest.reduce((sum, item) => sum + parseInt(item, 10), 0)}\u00a0other`;
    return [(word.length + value.length + 2) * 6.6 > room * lines ? '' : `${word} `, element('code', null, value)];
  }
  return facts.flatMap(([word, value], index) => [index > 0 ? ' · ' : '', `${word} `, element('code', null, value)]);
}

// The kind word, then the label with the chip `outside`. The box is wide
// enough for both lines (D435).
function outsideText(part) {
  return [
    element('div', 'l1', [markWord('mark-word'), kindNodes(part)]),
    element('div', 'l2', [
      element('span', 'label', part.label),
      element('span', 'chip outside-word', 'outside'),
    ]),
    part.line && element('div', 'fact-line', part.line),
    markWord('stale-word'),
  ];
}

const insideButton = (count, open) => markButton(`${count} inside`, open, 'Open: show the parts inside');

function markButton(text, act, title) {
  // Not a stop of Tab: the box is the stop (12f).
  const button = actionButton('inside', [text, element('span', 'sign', '›')], (event) => {
    event.stopPropagation();
    act();
  }, { tabindex: -1, title });
  button.addEventListener('dblclick', (event) => event.stopPropagation());
  return button;
}

function boxAttributes(place, cls, label, name) {
  return {
    class: cls, transform: `translate(${place.x} ${place.y})`, role: 'button', tabindex: 0,
    'aria-pressed': 'false', 'aria-label': label, 'data-label': label, 'data-part': name,
  };
}

// `look` is { outside, insideCount, open, readers }: `readers` are the
// readers of the Apps that use the part (D443).
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  const label = partName(part);
  const group = svgElement('g', boxAttributes(place, classes.join(' '), label, part.name));
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  const ending = look.insideCount > 0 ? insideButton(look.insideCount, look.open) : null;
  group.appendChild(placedText(place, '', look.outside ? outsideText(part) : levelText(part, ending, w, look.readers)));
  group.appendChild(svgElement('title', {}, partName(part)));
  return group;
}
