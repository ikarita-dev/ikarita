// The lists of the card (12e): the neighbours (14a), "Uses", "Used by",
// and "Entry points and pages".

function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : element('span', 'count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The first 30 rows, then the rest behind `and N more` (D314).
// What the map cannot say, one line for each fact.
function notKnown(title, lines) {
  return section('not-known', title, null, element('ul', 'not-known-list', lines.map((text) => element('li', null, text))));
}

// The rows after the first ones, closed.
function moreRows(words, rows) {
  return element('details', 'more-items', [element('summary', null, words), rows]);
}

function longList(cls, rows) {
  return [element('ul', cls, rows.slice(0, 30)),
    rows.length > 30 && moreRows(`and ${rows.length - 30} more`, element('ul', cls, rows.slice(30)))];
}

// The lines of now of the level of the parent, and the parts at depth 2
// or more of the impact walk (07b).
function neighboursOf(part, { levels, relations, parts }) {
  const level = levels.get(part.parent ?? '');
  const lines = [];
  (level ? level.places.lines : []).forEach((place, at) => {
    if (!place.removed) lines.push({ from: place.from, to: place.to, line: level.data.lines[at] });
  });
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name)
    .map((item) => ({ part: item[other], line: item.line, direct: directOf(item.line, relations), reads: folderReads(item.from, item.to, parts, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const own = namesInside(part.name, parts);
  const indirect = (forward) => [...walkFrom([part.name], lines, forward)].filter(([name, depth]) => depth > 1 && !own.has(name)).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

function partLink(part, cls, go) {
  return actionButton(`part-link ${cls}`, [element('span', 'link-kind', part.word), ' ', part.label], () => go(part.name));
}

// A sample of the line, the other part, how the relation was found (D48),
// and its places (D28).
function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct, reads }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return element('li', 'neighbour', [
      element('div', 'neighbour-head', [
        element('span', `line-sample ${how}`, null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      element('div', 'how', withCode(`${how}: ${foundWords(line, direct, reads)}`)),
      element('div', 'places', (direct ? direct.found : []).map((found) => placeNode(world.links, found.place, false))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? element('ul', 'neighbours', rows) : element('p', 'none-here', 'None in this picture.'),
    indirect > 0 && element('p', 'indirect-count', `Indirect: ${plural(indirect, 'more part')}, through the parts above.`),
  ]);
}

// The names of the parts inside a part, at each depth.
const namesInside = (name, all) => new Set(insideParts(name, all).map((part) => part.name));

function insideParts(name, all) {
  return [...all.values()].filter((part) => {
    for (let up = part.parent; up !== null; up = all.has(up) ? all.get(up).parent : null) if (up === name) return true;
    return false;
  });
}

// The entry points by interface type, label and place, then the pages by
// label and place (02b).
function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : INTERFACE_BADGES.findIndex(([value]) => value === item.item.interface));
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
  const badges = new Map(INTERFACE_BADGES);
  // A click on an address follows it (35a), when the map can.
  const numberOf = (item) => [world.reach.numbers.get(item)].find((number) => world.ways.routes.has(number));
  const row = ({ item, owner, page, change }) => element('li', 'entry', [
    element('div', 'entry-head', [
      element('span', 'badge entry-badge', page ? 'Page' : badges.get(item.interface) || item.interface),
      numberOf(item) === undefined ? element('span', 'entry-label', breakable(item.label))
        : actionButton('entry-label part-link', breakable(item.label), (event) => world.follow(numberOf(item), event.detail === 0), { title: 'Follow this address' }),
      change && element('span', `item-chip m-${change}`, change),
    ]),
    element('div', 'entry-place', [owner !== part && element('div', null, partLink(owner, 'owner', world.go)), placeNode(world.links, item.place, change === 'removed')]),
  ]);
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
