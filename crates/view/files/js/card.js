// The card of the selected part (12e): its head, its sections in order,
// the card of a removed part, the large card (D43, D96, D102) and the
// folded card (D1076).

const LARGER = 'M9.5 6.5 13.5 2.5M9.5 2.5h4v4M6.5 9.5 2.5 13.5M2.5 9.5v4h4';
const SMALLER = 'M13.5 2.5 9.5 6.5M9.5 2.5v4h4M2.5 13.5 6.5 9.5M2.5 9.5h4v4';
const FOLD = 'M3 12.5h10';
const UNFOLD = 'M4 6l4 4 4-4';

const cardButton = (text, primary, action) => actionButton(primary ? 'card-button primary' : 'card-button', text, (event) => action(event.detail === 0));

// The place of a part that is a folder, else false; '' is the folder of the
// repository. When the name of an app is not a path (a crate), its folder is
// the nearest one with a `Cargo.toml` (D1115).
function homeOf(part, { paths }) {
  const { path = '', line } = part.code;
  const named = pathOf(part) === '.' ? '' : `${pathOf(part)}/`;
  const own = path.startsWith(named) || part.role !== 'app' ? [named]
    : [...paths.keys()].flatMap((name) => name.split(/^(.*\/|)Cargo.toml$/)[1] ?? []);
  const home = own.filter((folder) => path.startsWith(folder)).sort().at(-1);
  return part.role !== 'outside' && line === null && home !== undefined && { path: home, line };
}

// `box` on the drawing has the words of the mark and says if the part is
// outside or open.
function cardHead(part, removed, box, world) {
  const home = homeOf(part, world);
  // The name, then the kind line (D270); the box has the kind word first.
  const head = div('card-head', [
    element('h2', removed ? 'card-label removed' : 'card-label', part.label),
    div('card-kind', kindAndOutputs(part)),
  ]);
  const words = box && world.view !== 'structure'
    ? nodes(box, '.mark-word, .stale-word') : [];
  if (words.length > 0) {
    const marks = [...box.classList].filter((cls) => /^(m|i)-/.test(cls)).join(' ');
    append(head, div(`card-marks ${marks}`, words.map((word) => span(word.className, word.dataset.word || word.textContent))));
  }
  const outside = box?.matches('.outside');
  const inside = box && !outside && !box.matches('.open-part') && !removed
    ? insideOf(world.levels.get(part.name), world.view === 'change') : 0;
  const { path } = part.code;
  return append(head, div('card-buttons', [
    inside > 0 && cardButton(`Open · ${plural(inside, 'part')} inside`, true, (keyboard) => world.open(part.name, keyboard)),
    outside && cardButton('Go to this part', true, () => world.show(part.name)),
    !removed && (home || path) && openNode(world, home || part.code, home ? 'Open the folder on GitHub' : `Read the file${world.read ? '' : ' on GitHub'}`, 'card-button'),
    cardButton('Close', false, () => world.close()),
  ]));
}

// The change of a part, in the change view.
const changeOf = (part, world) => world.view === 'change' && world.change && world.change.part(part.name);

// Each item on its line (28a).
const itemLines = (items) => items.map((item) => div(null, coded(item)));

// At most 5 changed files (D507).
function changedFiles(part, world) {
  const { files } = changeOf(part, world) || {};
  const rows = files && files.map((path) => div(null, nameNode(world, path)));
  return files && li('fact', [`${plural(files.length, 'file')} changed:`, rows.slice(0, 5), rows.length > 5 && moreRows(`+${rows.length - 5} more`, rows.slice(5))]);
}

// "Facts" of a part that is not code, or "What it does" with its texts and
// the age of the description (12e, D52, D117, D147, D516).
function aboutSection(part, removed, world) {
  // A fact that names a file or folders of the part opens them.
  const code = (value, { name }) => {
    if (name === 'shown-at') return itemLines(value.split(', '));
    if (name === 'folders') return value.split(', ').map((own, at) => [at > 0 && ', ', nameNode(world, `${pathOf(part)}/${own}/`, own)]);
    const [, before, file] = (name === 'package' ? /^(.* in )(\S+)$/ : /file$|^(schema|defined-in|default-of)$/.test(name) ? /^()(.+)$/ : /$^/).exec(value) || [];
    return coded(file ? [before, nameNode(world, file)] : value);
  };
  const facts = part.facts.length > 0 && ul('facts-list', [changedFiles(part, world), ...storeFacts(part).map(([word, value], at) => li('fact', [`${word} `, code(value, part.facts[at])]))]);
  const text = part.description;
  const bare = !isCode(part) || hasFacts(part);
  if (bare && !text) return section('about', 'Facts', null, world.edit(part, facts || noneHere('None.')));
  let content = [para('no-description', 'No description yet.'),
    para('agent-will', 'Your agent will describe this part the next time it changes it.')];
  if (text) {
    // The text of the description file, then the texts of the code. Two
    // texts, or an app with an output, name their sources (D117, D516).
    const { descriptionFile: own, manifestDescription: manifest, docComment: doc } = text;
    const texts = [[own, 'the description file'], [manifest, manifest?.file], [doc, 'the doc comment']].filter(([block]) => block);
    const named = texts.length > 1 || (!own && part.outputs.length > 0);
    content = texts.map(([block, from]) => div('text-block', [
      named && div('text-from', `From ${from}`), docText(block.text), block === own && writtenLine(own, world.links)]));
  }
  // The local server makes an age when its card opens (13b).
  const ageLine = (age) => para(changeOf(part, world)?.descriptionNotUpdated ? 'age earth' : 'age', ageWords(age), age.commit ? { title: age.commit } : null);
  const age = world.ages.get(part.name);
  if (text && !removed) content.push(age ? ageLine(age) : globalThis.{{NAME}}Age?.(part, world.ages, ageLine));
  const quiet = !removed && leftOutLine(world.leftOut.get(part.name) || []);
  return section('about', 'What it does', null, [
    removed ? content : world.edit(part, content),
    // The base class and the module of Ruby code (D424, D426).
    facts,
    quiet && para('left-out', quiet),
    removed && para('removed-since', `Removed since ${(world.compared.commit || '').slice(0, 7)}.`),
  ]);
}

// In the order of the small card; the large card puts "Uses" and "Used
// by" in its second column.
function cardSections(part, removed, world) {
  if (part.quiet) return div('card-columns', div('column-a', quietSections(part, world)));
  const unknown = !hasFiles(part) && NOT_KNOWN[part.role];
  const left = [
    !removed && [
      reachSection(part, world), routesSection(part, world), filesSection(part, world),
      // "Used for" comes first: what the app uses the service for (D322).
      part.role === 'data' && tablesSection(part, world),
      (part.role === 'outside' || part.role === 'data') && usedForSection(part, world),
    ],
    part.folder ? insideSection(part, world) : aboutSection(part, removed, world),
    // A host in the code does not prove a call in production (D308).
    unknown && notKnown('Not known from the code', hasFact(part, 'host') ? [...unknown, NOT_KNOWN_HOST] : unknown),
    part.tags.length > 0 && section('tags', 'Tags', null, div('tag-list', part.tags.map((tag) => span('tag', tag)))),
    !removed && entrySection(part, world),
    section('code', 'Code', null, [
      div(null, placeNode(world, [part.role !== 'app' && homeOf(part, world)].find((home) => home?.path) || part.code, removed)),
      para('stable-name', [part.folder ? 'Name: ' : 'Stable name: ', coded(part.name)]),
    ]),
    !removed && limitSection(world.limits.get(part.name), world),
  ];
  // A removed part has no neighbours of now (12e).
  const near = removed ? { uses: [], usedBy: [] } : neighboursOf(part, world);
  return div('card-columns', [div('column-a', left), div('column-b', [
    neighbourSection('uses', 'Uses', near.uses, near.indirectUses, world),
    neighbourSection('used-by', 'Used by', near.usedBy, near.indirectUsedBy, world),
  ])]);
}

// A button with only an icon, and the function that gives it its words.
function iconButton(className, act) {
  const icon = svgNode('path');
  const button = actionButton(className, svgNode('svg', { width: 16, height: 16, ...UNSAID }, icon), act);
  return [button, (words, path) => {
    put(button, 'aria-label', words);
    button.title = words;
    put(icon, 'd', path);
  }];
}

// The large card makes `covered` inert; `onSize(large)` runs after the
// button of the size, and `onFold(folded)` after the one of the fold.
function makeCard(stage, covered, onSize, onFold) {
  const [size, saySize] = iconButton('card-size', () => {
    setLarge(!large());
    onSize(large());
  });
  const [fold, sayFold] = iconButton('card-size card-fold', () => {
    setFolded(!folded());
    onFold(folded());
  });
  const content = div('card-content');
  const body = div('card-body', content);
  const card = element('section', 'card', [fold, size, body], { role: 'region' });
  card.hidden = true;
  stage.appendChild(card);
  let shown = null;
  // Where the text was when the card was folded.
  let top = 0;
  const folded = () => card.matches('.folded');
  const large = () => !card.hidden && card.matches('.large');
  function setLarge(on) {
    card.classList.toggle('large', on);
    for (const node of covered) node.inert = on;
    saySize(on ? 'Make the card smaller' : 'Make the card larger', on ? SMALLER : LARGER);
  }
  // Folded, the style leaves one line of the head: a new part shows there.
  function setFolded(on) {
    if (on) top = body.scrollTop;
    card.classList.toggle('folded', on);
    put(fold, 'aria-expanded', !on);
    sayFold(on ? 'Show the card' : 'Fold the card', on ? UNFOLD : FOLD);
    // To set it makes the browser place the complete page.
    if (top) body.scrollTop = top;
  }
  const below = () => !large() && !folded() && card.offsetTop > stage.clientHeight / 4;
  setLarge(false);
  setFolded(false);
  function fill(key, label, nodes) {
    card.hidden = false;
    card.classList.remove('of-way');
    put(card, 'aria-label', label);
    content.replaceChildren();
    append(content, nodes);
    if (shown !== key) body.scrollTop = top = 0;
    shown = key;
  }
  return {
    // No card for null; the next card is small, and not folded.
    show(part, removed, box, world) {
      if (part === null) {
        card.hidden = true;
        setLarge(false);
        setFolded(false);
        shown = null;
        return;
      }
      fill(part.name, `Card of ${part.label}`, [cardHead(part, removed, box, world), cardSections(part, removed, world)]);
    },
    // The card of an address (35a), small at first; `focus` for the keyboard.
    showWay(way, title, world, focus) {
      setLarge(false);
      fill(way, `Card of the address ${title}`, wayCard(way, title, world));
      card.classList.add('of-way');
      if (focus) pick(content, '.card-button').focus();
    },
    // The list of the changes, and one change (`why.js`): it comes when a
    // selection ends, so it is not folded.
    fill(key, label, nodes) {
      if (shown !== key) setFolded(false);
      fill(key, label, nodes);
    },
    isLarge: large,
    makeSmall() {
      setLarge(false);
      onSize(false);
    },
    // The width of the stage right of the small card, 390 px; else 0 (12b).
    room: () => (card.hidden || large() || folded() || below() ? 0 : stage.clientWidth - card.offsetLeft),
    // The height over the card of an address in a narrow window (35a).
    height: () => (below() ? card.offsetTop : Infinity),
  };
}
