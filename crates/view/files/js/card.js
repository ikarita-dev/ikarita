// The card of the selected part (12e): its head, its sections in order,
// the card of a removed part, and the large card (D43, D96, D102).

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';

function cardButton(text, primary, action) {
  return actionButton(primary ? 'card-button primary' : 'card-button', text, (event) => action(event.detail === 0));
}

// `box` on the drawing has the words of the mark and says if the part is
// outside or open.
function cardHead(part, removed, box, world) {
  // The name, then the kind line (D270); the box has the kind word first.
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

// The changed files of a folder of files, at most 5 (28a, D507).
function changedFiles(part, world) {
  const files = (world.view === 'change' && world.change && (world.change.part(part.name) || {}).files) || [];
  const more = files.length > 5 ? `, +${files.length - 5} more` : '';
  return files.length > 0 && element('p', 'changed-files', withCode(`${plural(files.length, 'file', 'files')} changed: ${files.slice(0, 5).map((file) => `\`${file}\``).join(', ')}${more}`));
}

// "Facts" of a part that is not code, or "What it does" with the age of
// the description (12e, D52, D117, D147).
function aboutSection(part, removed, world) {
  // Each page that shows a content folder is on its line (28a).
  const code = (word, value) => (word === FACT_WORDS['shown-at']
    ? value.split(', ').map((item) => element('div', null, item[0] === '+' ? item : element('code', null, item))) : element('code', null, value));
  const facts = part.facts.length > 0 && element('ul', 'facts-list', storeFacts(part).map(([word, value]) => element('li', 'fact', [`${word} `, code(word, value)])));
  if (!isCode(part) || hasFiles(part)) return section('about', 'Facts', null, [facts || element('p', 'none-here', 'None.'), changedFiles(part, world)]);
  const text = part.description;
  const content = [];
  // An app with an output has a manifest that can have a text, so the card
  // names the source of each text (D117). After a template: what the agent
  // will do (23a).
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
  if (facts) content.push(facts);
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

// In the order of the small card; the large card puts "Uses" and "Used
// by" in its second column.
function cardSections(part, removed, world) {
  const left = [part.folder ? insideSection(part, world) : aboutSection(part, removed, world)];
  // "Used for" comes first: what the app uses the service for (D322).
  if (!removed && (part.role === 'outside' || part.role === 'data')) left.unshift(usedForSection(part, world));
  const unknown = !hasFiles(part) && NOT_KNOWN[part.role];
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
    element('div', null, placeNode(world.links, hasFiles(part) ? { path: `${part.name.slice(part.name.indexOf(':') + 1)}/`, line: null } : part.code, removed)),
    element('p', 'stable-name', [part.folder ? 'Name: ' : 'Stable name: ', element('code', null, part.name)]),
  ]));
  if (!removed) left.push(limitSection(world.limits.get(part.name), world.links));
  // A removed part has no neighbours of now (12e).
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world);
  return element('div', 'card-columns', [element('div', 'column-a', left), element('div', 'column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

// The large card makes `covered` inert; `onSize(large)` runs after the
// button of the size.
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
    // No card for null; the next card is small.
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
    // The width of the stage right of the small card, 390 px; else 0 (12b).
    room: () => (card.hidden || large() ? 0 : stage.clientWidth - card.offsetLeft),
  };
}
