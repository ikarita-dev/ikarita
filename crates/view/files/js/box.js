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
function levelText(part, ending, width) {
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', part.label.length * LABEL_CHAR > width - 22 ? 'label wraps' : 'label', part.label),
  ];
  if (!isCode(part)) {
    const facts = [];
    storeFacts(part).forEach(([word, value], index) => {
      if (index > 0) facts.push(' · ');
      facts.push(`${word} `, element('code', null, value));
    });
    lines.push(element('div', 'summary', facts));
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

// The room of the kind word of an outside box in px, beside the chip
// `outside`: a word of n characters is n × 6.2 px wide (monospace).
const OUTSIDE_ROOM = { outside: 60, job: 67 };

// The text of an outside box: the kind word with the chip `outside`, and
// the label.
function outsideText(part) {
  const kind = kindNodes(part);
  if (part.word.length * 6.2 > (OUTSIDE_ROOM[part.role] || 91)) kind.at(-1).classList.add('long');
  return [
    element('div', 'l1', [
      markWord('mark-word'),
      kind,
      element('span', 'chip outside-word', 'outside'),
    ]),
    element('div', 'label', part.label),
    markWord('stale-word'),
  ];
}

// The button `<n> inside ›`, which opens the part.
function insideButton(count, open) {
  const button = element('button', 'inside', [`${count} inside`, element('span', 'sign', '›')]);
  button.type = 'button';
  // Not a stop of Tab: the box is the stop (12f).
  button.tabIndex = -1;
  button.title = 'Open: show the parts inside';
  button.addEventListener('click', (event) => {
    event.stopPropagation();
    open();
  });
  button.addEventListener('dblclick', (event) => event.stopPropagation());
  return button;
}

// One box. `place` is its place; `look` says what it is:
// { outside, insideCount, open }.
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  const label = partName(part);
  const group = svgElement('g', {
    class: classes.join(' '),
    transform: `translate(${place.x} ${place.y})`,
    role: 'button',
    tabindex: 0,
    'aria-pressed': 'false',
    'aria-label': label,
    'data-label': label,
    'data-part': part.name,
  });
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  const ending = look.insideCount > 0 ? insideButton(look.insideCount, look.open) : null;
  group.appendChild(placedText(place, '', look.outside ? outsideText(part) : levelText(part, ending, w)));
  group.appendChild(svgElement('title', {}, partName(part)));
  return group;
}
