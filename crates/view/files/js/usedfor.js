// "Used for" of an outside service, a web address and a database (22d,
// D322, D325): each part that uses it, by the path of its parent, with
// its description and how the code reaches it.

// The parts above a part, the top first.
function partsAbove(part, all) {
  const above = [];
  for (let up = part.parent; up !== null && all.has(up); up = all.get(up).parent) above.unshift(all.get(up));
  return above;
}

// The word of the folded rows of a group (D325).
function foldWord(rows) {
  const all = (end) => rows.every((row) => end.test(row.word));
  return all(/ file$/) ? 'files' : all(/module$/) ? 'modules' : 'parts';
}

// The tables that the files of the open folder ask (33i), when the box names
// only some of them, or when a file outside asks one for the folder.
function tablesSection(part, { places }) {
  const lines = places.boxes.find((place) => place.part === part.name)?.aside?.split('\n');
  return lines && section('tables', 'Tables asked from here', lines.length, longList('facts-list', lines.map((line) => element('li', 'fact', breakable(line)))));
}

function usedForSection(part, world) {
  const found = new Map(world.relations.filter((r) => r.to === part.name && world.parts.has(r.from)).map((r) => [r.from, r]));
  const users = [...found.keys()].map((name) => world.parts.get(name));
  // A part that holds another user is no row: the part inside says more.
  const holders = new Set(users.flatMap((user) => partsAbove(user, world.parts).map((up) => up.name)));
  const rows = users.filter((user) => !holders.has(user.name));
  const groups = new Map();
  for (const user of rows) {
    // A folder of the picture only groups boxes: it is not in the path.
    const path = partsAbove(user, world.parts).filter((up) => !up.folder).map((up) => up.label).join(' › ');
    groups.set(path, [...(groups.get(path) || []), user]);
  }
  const row = (user) => element('li', 'used-row', [
    partLink(user, 'used-part', world.go),
    user.description ? element('p', 'doc', withCode(user.description.summary)) : element('p', 'no-description', 'no description yet'),
    element('div', 'how', withCode(foundWords({ insideCount: 0 }, found.get(user.name)))),
  ]);
  const list = [...groups].sort(([a], [b]) => codeOrder(a, b)).map(([path, group]) => {
    // Two or more rows with no description are one line.
    const bare = group.filter((user) => !user.description);
    const fold = bare.length > 1;
    const shown = fold ? group.filter((user) => user.description) : group;
    const more = fold && `${bare.length}${shown.length > 0 ? ' more' : ''} ${foldWord(bare)}${path && ` in \`${path}\``} with no description yet`;
    return element('li', 'used-group', [
      path && element('div', 'used-path', `${path} ›`),
      element('ul', 'used-rows', [
        ...shown.sort((a, b) => codeOrder(a.label, b.label)).map(row),
        more && element('li', 'used-row used-more', withCode(more)),
      ]),
    ]);
  });
  return section('used-for', 'Used for', rows.length,
    list.length > 0 ? element('ul', 'used-list', list) : element('p', 'none-here', 'No part of the code uses it in this map.'));
}
