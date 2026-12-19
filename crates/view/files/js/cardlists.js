// The lists of the card (12e): the neighbours (14a), "Uses", "Used by",
// and "Entry points and pages".

// A section: a heading, with a count in a chip, then its content.
function section(cls, title, count, content) {
  const heading = element('h3', 'card-heading', [title, count === null ? null : element('span', 'count-chip', count)]);
  return element('section', `card-section ${cls}`, [heading, content]);
}

// The neighbours of a part S (07b): the lines of now of the level of its
// parent, and the parts at depth 2 or more of the impact walk.
function neighboursOf(part, levels, relations) {
  const level = levels.get(part.parent === null ? '' : part.parent);
  const lines = [];
  (level ? level.places.lines : []).forEach((place, at) => {
    if (!place.removed) lines.push({ from: place.from, to: place.to, line: level.data.lines[at] });
  });
  const items = (mine, other) => lines.filter((item) => item[mine] === part.name)
    .map((item) => ({ part: item[other], line: item.line, direct: directOf(item.line, relations) }))
    .sort((a, b) => codeOrder(a.part, b.part));
  const indirect = (forward) => [...walkFrom([part.name], lines, forward).values()].filter((depth) => depth > 1).length;
  return { uses: items('from', 'to'), usedBy: items('to', 'from'), indirectUses: indirect(true), indirectUsedBy: indirect(false) };
}

// A link to a part: its kind word and its label.
function partLink(part, cls, go) {
  const link = element('button', `part-link ${cls}`, [element('span', 'link-kind', part.word), ' ', part.label], { type: 'button' });
  link.addEventListener('click', () => go(part.name));
  return link;
}

// "Uses" or "Used by": a sample of the line, the other part, how the
// relation was found (D48), and its places (D28).
function neighbourSection(cls, title, items, indirect, world) {
  const rows = items.map(({ part, line, direct }) => {
    const how = line.exact ? 'exact' : 'approximate';
    return element('li', 'neighbour', [
      element('div', 'neighbour-head', [
        element('span', line.exact ? 'line-sample' : 'line-sample approximate', null, { title: how }),
        partLink(world.parts.get(part), 'neighbour-part', world.go),
      ]),
      element('div', 'how', withCode(`${how}: ${foundWords(line, direct)}`)),
      element('div', 'places', (direct ? direct.found : []).map((found) => placeNode(world.links, found.place, false))),
    ]);
  });
  return section(cls, title, items.length, [
    rows.length > 0 ? element('ul', 'neighbours', rows) : element('p', 'none-here', 'None in this picture.'),
    indirect > 0 && element('p', 'indirect-count', `Indirect: ${plural(indirect, 'more part', 'more parts')}, through the parts above.`),
  ]);
}

// The parts inside a part, at each depth.
function insideParts(name, all) {
  return [...all.values()].filter((part) => {
    for (let up = part.parent; up !== null; up = all.has(up) ? all.get(up).parent : null) if (up === name) return true;
    return false;
  });
}

// The order of 02b: the entry points by interface type, label and place,
// then the pages by label and place.
function itemOrder(a, b) {
  const rank = (item) => (item.page ? 9 : INTERFACE_BADGES.findIndex(([value]) => value === item.item.interface));
  const [p, q] = [a.item.place, b.item.place];
  return rank(a) - rank(b) || codeOrder(a.item.label, b.item.label) || codeOrder(p.path, q.path)
    || (p.line === null ? -1 : p.line) - (q.line === null ? -1 : q.line);
}

// "Entry points and pages" of the part and its parts inside (D33, D111),
// or null.
function entrySection(part, world) {
  const items = [];
  const owners = [part, ...insideParts(part.name, world.parts)];
  for (const owner of owners) {
    for (const item of owner.entryPoints) items.push({ item, owner, page: false, change: null });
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
  const rows = items.sort(itemOrder).map(({ item, owner, page, change }) => element('li', 'entry', [
    element('div', 'entry-head', [
      element('span', 'badge entry-badge', page ? 'Page' : badges.get(item.interface) || item.interface),
      element('span', 'entry-label', item.label.split(/(?<=\/)/).map((piece) => [piece, element('wbr')])),
      owner !== part && [' · ', partLink(owner, 'owner', world.go)],
      change && element('span', `item-chip m-${change}`, change),
    ]),
    element('div', 'entry-place', placeNode(world.links, item.place, change === 'removed')),
  ]));
  // The first 30 items, then the rest behind `and N more` (D314).
  return section('entries', 'Entry points and pages', items.length, [
    element('ul', 'entry-list', rows.slice(0, 30)),
    rows.length > 30 && element('details', 'more-items', [element('summary', null, `and ${rows.length - 30} more`), element('ul', 'entry-list', rows.slice(30))]),
  ]);
}
