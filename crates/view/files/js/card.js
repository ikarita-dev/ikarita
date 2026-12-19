// The card of the selected part (12e): its head, its sections in order,
// the card of a removed part, and the large card (D43, D96, D102).

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';

function cardButton(text, primary, action) {
  const button = element('button', primary ? 'card-button primary' : 'card-button', text, { type: 'button' });
  button.addEventListener('click', (event) => action(event.detail === 0));
  return button;
}

// The head. `box` is the box of the part on the drawing: it has the words
// of the mark and says if the part is outside or open.
function cardHead(part, removed, box, world) {
  // The name first, then the kind line under it (D270); the box keeps the
  // kind word above the name.
  const head = element('div', 'card-head', [
    element('h2', removed ? 'card-label removed' : 'card-label', part.label),
    element('div', 'card-kind', [kindNodes(part), outputWords(part).map((word) => element('span', 'chip', word))]),
  ]);
  const words = box && world.view !== 'structure'
    ? [...box.querySelectorAll('.mark-word, .stale-word')].filter((word) => !word.hidden) : [];
  if (words.length > 0) {
    const marks = [...box.classList].filter((cls) => /^(m|i)-/.test(cls)).join(' ');
    append(head, element('div', `card-marks ${marks}`, words.map((word) => element('span', word.className, word.textContent))));
  }
  const buttons = [];
  const outside = box && box.classList.contains('outside');
  const inside = box && !outside && !box.classList.contains('open-part') && !removed
    ? insideOf(world.levels.get(part.name), world.view === 'change') : 0;
  if (inside > 0) {
    buttons.push(cardButton(`Open · ${plural(inside, 'part', 'parts')} inside`, true, (keyboard) => world.open(part.name, keyboard)));
  }
  if (outside) buttons.push(cardButton('Go to this part', true, () => world.show(part.name)));
  buttons.push(cardButton('Close', false, () => world.close()));
  append(head, element('div', 'card-buttons', buttons));
  return head;
}

// "Facts" of a part that is not code, or "What it does" of a code part with the age
// of its description (12e, D52, D117, D147).
function aboutSection(part, removed, world) {
  if (!isCode(part)) {
    const facts = storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, element('code', null, value)]));
    return section('about', 'Facts', null, facts.length > 0 ? element('ul', 'facts-list', facts) : element('p', 'none-here', 'None.'));
  }
  const text = part.description;
  const content = [];
  // An app with an output is built from a manifest that can have a text, so
  // its card names the source of each text (D117).
  // Before a template only the words; after it, what the agent will do (23a).
  if (!text) {
    content.push(element('p', 'no-description', 'No description in the code.'), world.templated
      ? element('p', 'agent-will', 'Your agent will add the description, using your template, the next time it changes this file.')
      : world.template.button(part));
  }
  // A program inside a Rails app has only the text of its manifest (D440).
  else if (part.role !== 'app' && !text.docComment && text.manifestDescription) content.push(docText(text.manifestDescription.text));
  else if (part.role !== 'app' || part.outputs.length === 0) content.push(text.docComment ? docText(text.docComment.text) : null);
  else {
    const manifest = text.manifestDescription;
    for (const [from, block] of [[manifest && `From ${manifest.file}`, manifest], ['From the doc comment', text.docComment]]) {
      if (block) content.push(element('div', 'text-block', [element('div', 'text-from', from), docText(block.text)]));
    }
  }
  // The base class and the module of Ruby code (D424, D426).
  const facts = storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, element('code', null, value)]));
  if (facts.length > 0) content.push(element('ul', 'facts-list', facts));
  const age = text && !removed ? world.ages.get(part.name) : null;
  if (ageWords(age)) {
    const changed = world.view === 'change' && world.change && world.change.part(part.name);
    content.push(element('p', changed && changed.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age),
      age.commit ? { title: age.commit } : null));
  }
  const quiet = removed ? null : leftOutLine(world.leftOut.get(part.name) || []);
  if (quiet) content.push(element('p', 'left-out', quiet));
  if (removed) content.push(element('p', 'removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`));
  return section('about', 'What it does', null, (!removed && world.template.preview(part, content)) || content);
}

// The sections, in the order of the small card; the large card puts
// "Uses" and "Used by" in the second column.
function cardSections(part, removed, world) {
  const left = [part.folder ? insideSection(part, world) : aboutSection(part, removed, world)];
  // "Used for" comes first: what the app uses the service for (D322).
  if (!removed && (part.role === 'outside' || part.role === 'data')) left.unshift(usedForSection(part, world));
  const unknown = NOT_KNOWN[part.role];
  if (unknown) {
    // A host in the code does not prove a call in production (D308).
    const lines = part.facts.some((fact) => fact.name === 'host') ? [...unknown, NOT_KNOWN_HOST] : unknown;
    left.push(section('not-known', 'Not known from the code', null, element('ul', 'not-known-list', lines.map((text) => element('li', null, text)))));
  }
  if (part.tags.length > 0) {
    left.push(section('tags', 'Tags', null, element('div', 'tag-list', part.tags.map((tag) => element('span', 'tag', tag)))));
  }
  if (!removed) left.push(entrySection(part, world));
  left.push(section('code', 'Code', null, [
    element('div', null, placeNode(world.links, part.code, removed)),
    element('p', 'stable-name', [part.folder ? 'Name: ' : 'Stable name: ', element('code', null, part.name)]),
  ]));
  if (!removed) left.push(limitSection(world.limits.get(part.name), world.links));
  // A removed part has no neighbours of now (12e).
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world.levels, world.relations);
  return element('div', 'card-columns', [element('div', 'column-a', left), element('div', 'column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

// The card over the stage. The large card makes `covered` inert;
// `onSize(large)` runs after the button of the size.
function makeCard(stage, covered, onSize) {
  const icon = svgElement('path', {});
  const size = element('button', 'card-size', svgElement('svg', { width: 16, height: 16, 'aria-hidden': 'true' }, icon), { type: 'button' });
  const content = element('div', 'card-content');
  const body = element('div', 'card-body', content);
  const card = element('section', 'card', [size, body], { role: 'region' });
  card.hidden = true;
  stage.appendChild(card);
  let shown = null;
  const large = () => !card.hidden && card.classList.contains('large');
  function setLarge(on) {
    card.classList.toggle('large', on);
    for (const node of covered) node.inert = on;
    const words = on ? 'Make the card smaller' : 'Make the card larger';
    size.setAttribute('aria-label', words);
    size.title = words;
    icon.setAttribute('d', on ? SMALLER : LARGER);
  }
  size.addEventListener('click', () => {
    setLarge(!large());
    onSize(large());
  });
  setLarge(false);
  return {
    // The card of a part, or no card (null); the next card is small.
    show(part, removed, box, world) {
      card.hidden = part === null;
      if (part === null) {
        setLarge(false);
        shown = null;
        return;
      }
      card.setAttribute('aria-label', `Card of ${part.label}`);
      content.replaceChildren(cardHead(part, removed, box, world), cardSections(part, removed, world));
      if (shown !== part.name) body.scrollTop = 0;
      shown = part.name;
    },
    isLarge: large,
    makeSmall() {
      setLarge(false);
      onSize(false);
    },
    // The room of the small card (12b): the width of the stage at the
    // right of its left side, 390 px; 0 with no small card.
    room: () => (card.hidden || large() ? 0 : stage.clientWidth - card.offsetLeft),
  };
}
