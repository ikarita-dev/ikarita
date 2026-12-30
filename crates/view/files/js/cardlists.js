// The lists of the card (12e): the neighbours (14a), "Uses", "Used by",
// and "Entry points and pages".

function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : span('count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The first 30 rows, then the rest behind `and N more` (D314).
// What the map cannot say, one line for each fact.
const notKnown = (title, lines) => section('not-known', title, null, ul('not-known-list', lines.map((text) => li(null, text))));

// The rows after the first ones, closed.
const moreRows = (words, rows) => element('details', 'more-items', [element('summary', null, words), rows]);

function longList(cls, rows) {
  return [ul(cls, rows.slice(0, 30)),
    rows.length > 30 && moreRows(`and ${rows.length - 30} more`, ul(cls, rows.slice(30)))];
}

// The lines of now of the level of the parent, and the parts at depth 2
// or more of the impact walk (07b).
function neighboursOf(part, { levels, relations, parts, top }) {
  // Another App is a box of the picture of the App in the root folder.
  const level = levels.get(part.parent ?? (isCode(part) && part.name !== top ? top : null));
  const lines = (level ? level.lines : []).filter((line) => !line.removed && parts.has(line.to));
  const frames = level ? framesOf(level, parts) : new Map();
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name && !frames.has(item[other]))
    .map((item) => ({ part: item[other], line: item, direct: directOf(item, relations), reads: folderReads(item, parts, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const indirect = (forward) => [...walkFrom(level ? walkSeeds(level, part.name) : [], walkLines(lines), forward, frames)].filter(([name, depth]) => depth > 1 && parts.has(name) && !frames.has(name) && !isIn(parts, name, part.name)).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

const partLink = (part, cls, go) => actionButton(`part-link ${cls}`, [span('link-kind', part.word), ' ', part.label], () => go(part.name));

// A sample of the line, the other part, how the relation was found (D48),
// and its places (D28).
function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct, reads }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return li('neighbour', [
      div('neighbour-head', [
        span(`line-sample ${how}`, null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      div('how', withCode(`${how}: ${foundWords(line, direct, reads)}`)),
      div('places', (direct ? direct.found : []).map((found) => placeNode(world, found.place))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? ul('neighbours', rows) : noneHere('None in this picture.'),
    indirect > 0 && para('indirect-count', `Indirect: ${plural(indirect, 'more part')}, through the parts above.`),
  ]);
}

const insideParts = (name, all) => [...all.values()].filter((part) => part.name !== name && isIn(all, part.name, name));

const badgeOf = (name) => INTERFACE_BADGES.findIndex((word) => word.toLowerCase() === name);

// The entry points by interface type, label and place, then the pages by
// label and place (02b).
function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : badgeOf(item.item.interface));
  const [p, q] = [a.item.place, b.item.place];
  return rank(a) - rank(b) || codeOrder(a.item.label, b.item.label) || codeOrder(p.path, q.path)
    || (p.line ?? -1) - (q.line ?? -1);
}

// "Entry points and pages" of the part and its parts inside (D33, D111).
function entrySection(part, world) {
  const items = [];
  const owners = [part, ...insideParts(part.name, world.parts)];
  for (const owner of owners) {
    // The card of the way in has the routes in their own list (33a).
    for (const item of owner.entryPoints) if (item.interface !== 'rest' || !hasFacts(part) || hasFiles(part)) items.push({ item, owner, page: false, change: null });
    for (const item of owner.pages) items.push({ item, owner, page: true, change: null });
  }
  const changes = world.view === 'change' && world.change
    ? [...owners, ...insideParts(part.name, new Map([...world.parts, ...world.removed])).filter((p) => world.removed.has(p.name))] : [];
  for (const owner of changes) {
    const changed = world.change.part(owner.name);
    for (const [marks, page] of changed ? [[changed.entryPoints, false], [changed.pages, true]] : []) {
      for (const mark of marks) {
        const same = JSON.stringify(mark.item);
        const found = items.find((item) => item.owner === owner && item.page === page && JSON.stringify(item.item) === same);
        if (mark.change === 'removed') items.push({ item: mark.item, owner, page, change: 'removed' });
        else if (found) found.change = mark.change;
      }
    }
  }
  if (items.length === 0) return null;
  // An address that the map can follow is the link of its row (35a), and its
  // place is a quiet one. Else the place is the only link (D1171).
  const numberOf = (item) => [world.reach.numbers.get(item)].find((number) => world.ways.routes.has(number));
  const row = ({ item, owner, page, change }) => {
    const number = numberOf(item);
    const isLink = number !== undefined;
    const label = isLink ? item.label.replace(/^ANY /, '') : item.label;
    return li('entry', [
      div('entry-head', [
        span('badge entry-badge', page ? 'Page' : INTERFACE_BADGES[badgeOf(item.interface)] || item.interface),
        isLink ? actionButton('place link entry-label', breakable(label), followRoute(owner, number, world), { title: FOLLOW, 'aria-label': `Follow ${label}` }) : span('entry-label', breakable(label)),
        change && span(`item-chip m-${change}`, change),
      ]),
      div('entry-place', [
        owner !== part && div(null, partLink(owner, 'owner', world.go)),
        placeNode(world, item.place, change === 'removed', undefined, isLink ? 'place' : undefined),
      ]),
    ]);
  };
  const list = (some) => longList('entry-list', some.map(row));
  items.sort(itemOrder);
  const title = 'Entry points and pages';
  // The App, and each list that hides an address behind `and N more`.
  return (part.role === 'app' || items.length > 30) && items.some(({ item }) => numberOf(item) !== undefined)
    ? findSection('entries', title, null, (finds) => {
      const found = items.filter(({ item }) => finds(item.label.replace(/^\S+ /, '')));
      return [found.length, list(found)];
    }, 'button.entry-label')
    : section('entries', title, items.length, list(items));
}

// `Inside` of a folder: each item as a link, by label, and the relations
// between them.
function insideSection(part, world) {
  const items = part.folder.items.map((name) => world.parts.get(name)).sort(byLabel);
  const count = part.folder.relations;
  return section('inside-items', 'Inside', items.length, [
    ul('inside-list', items.map((item) => li(null, partLink(item, 'inside-part', world.show)))),
    count > 0 && para('inside-relations', `${plural(count, 'relation')} between the parts inside.`),
  ]);
}
