// The box of a part (12b): its group, shape, text and title.

// A word of a mark (12c), hidden with no mark: first on line 1, or under
// the description ("description not updated").
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// A label wider than its box goes onto a second line, and the
// description then has one line (D432): 8.4 px for each character, a
// little more than the 8.1 px of the font, so a label never gets cut.
const LABEL_CHAR = 8.4;

// The text of a box: the kind word and chips, the label, the description
// or the facts, and the badges.
function levelText(part, ending, width, readers) {
  const wraps = part.label.length * LABEL_CHAR > width - 22;
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', wraps ? 'label wraps' : 'label', part.label),
  ];
  if (!isCode(part)) {
    lines.push(element('div', 'summary', boxFacts(part, width, wraps ? 1 : 2, readers)));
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

// The facts on the box of a part that is not code: one package (D438), or
// the first fact of a data store, with no word when it does not fit
// (D442), or each fact. An outside service has 17 px padding on each side.
function boxFacts(part, width, lines, readers) {
  const room = width - (part.role === 'outside' ? 34 : 22);
  const words = packageWords(part, room, lines, readers);
  if (words) return words;
  const facts = storeFacts(part);
  if (part.role === 'data' && facts.length > 0) {
    const [word, value] = facts[0];
    return [(word.length + value.length + 2) * 6.6 > room * lines ? '' : `${word} `, element('code', null, value)];
  }
  return facts.flatMap(([word, value], index) => [index > 0 ? ' · ' : '', `${word} `, element('code', null, value)]);
}

// The text of an outside box: the kind word on line 1, the label with the
// chip `outside` on line 2. The box is wide enough for both lines, so no
// word is cut (D435).
function outsideText(part) {
  return [
    element('div', 'l1', [markWord('mark-word'), kindNodes(part)]),
    element('div', 'l2', [
      element('span', 'label', part.label),
      element('span', 'chip outside-word', 'outside'),
    ]),
    markWord('stale-word'),
  ];
}

// The button `<n> inside ›`, which opens the part.
function insideButton(count, open) {
  // Not a stop of Tab: the box is the stop (12f).
  const button = actionButton('inside', [`${count} inside`, element('span', 'sign', '›')], (event) => {
    event.stopPropagation();
    open();
  }, { tabindex: -1, title: 'Open: show the parts inside' });
  button.addEventListener('dblclick', (event) => event.stopPropagation());
  return button;
}

// The group of a box: a button with its label, at its place.
function boxAttributes(place, cls, label, name) {
  return {
    class: cls, transform: `translate(${place.x} ${place.y})`, role: 'button', tabindex: 0,
    'aria-pressed': 'false', 'aria-label': label, 'data-label': label, 'data-part': name,
  };
}

// One box. `place` is its place; `look` says what it is:
// { outside, insideCount, open, readers }: `readers` are the readers of
// the Apps that use the part (D443).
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
