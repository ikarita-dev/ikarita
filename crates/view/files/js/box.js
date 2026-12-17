// The box of a part (12b, "The box of a part", "The box of an outside
// part", "The box of the open part and the frame"): its group, its shape,
// its text in a foreignObject, and its title.

// A word of a mark (12c), hidden with no mark: the word of the mark is the
// first item of line 1, and the word "description not updated" is a line
// under the description. Both are inside the box, where no line goes.
function markWord(cls) {
  const word = element('span', cls);
  word.hidden = true;
  return word;
}

// The text of a box of the level: the kind word with one chip for each
// output, the label, the description or the facts, and the badges with
// the count of the parts inside.
function levelText(part, ending) {
  const lines = [
    element('div', 'l1', [
      markWord('mark-word'),
      kindNodes(part),
      outputWords(part).map((word) => element('span', 'chip', word)),
    ]),
    element('div', 'label', part.label),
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

// The room of the kind word of an outside box, beside the chip `outside`,
// in px: a sign and the slanted sides of a shape take room. The font is
// monospace, so a word of n characters is n × 6.2 px wide.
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
  // Not a stop of Tab: the box is the stop (12f, "The order of Tab"); the
  // keyboard opens the part with the button `Open` of the card, or Enter
  // in the tree.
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
// { outside, openCount (the box of the open part), insideCount, open }.
function boxGroup(place, part, look) {
  const { width: w, height: h } = place;
  const shape = shapeOf(part, w, h);
  const classes = ['box'];
  if (look.outside) classes.push('outside');
  if (!isCode(part)) classes.push({ data: 'store', outside: 'outside-service' }[part.role] || part.role);
  if (look.openCount !== null) classes.push('open-part');
  let label = partName(part);
  if (look.openCount !== null) label += `, open, ${plural(look.openCount, 'part', 'parts')} inside`;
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
  if (look.frame) group.appendChild(look.frame);
  group.appendChild(svgElement('path', { class: 'shape', d: shape.path }));
  if (shape.extra) group.appendChild(svgElement('path', { class: 'shape-extra', d: shape.extra }));
  let ending = null;
  if (look.openCount !== null) {
    ending = element('span', 'count', plural(look.openCount, 'part', 'parts'));
  } else if (look.insideCount > 0) {
    ending = insideButton(look.insideCount, look.open);
  }
  const text = element('div', 'text', look.outside ? outsideText(part) : levelText(part, ending));
  text.style.width = `${w}px`;
  text.style.height = `${h}px`;
  const holder = svgElement('foreignObject', { x: 0, y: 0, width: w, height: h });
  holder.appendChild(text);
  group.appendChild(holder);
  group.appendChild(svgElement('title', {}, partName(part)));
  return group;
}
