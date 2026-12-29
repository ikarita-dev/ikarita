// What only the page of the local server can do (23b): the edit of a
// description, the text of a file, the reasons of the changes and its
// button `Share`. The server sends their code next to the page; no page in
// a file and no shared page holds this file.

// Puts the new description of a part (29c) in the data and in the snapshot
// that `Share` sends, and in the counts of its pictures.
function keepDescription(data, part, description) {
  const sent = JSON.parse(dataText());
  const first = !part.description && isCode(part) && !hasFacts(part);
  for (const { now, levels } of [data, sent]) {
    const at = now.parts.findIndex((item) => item.name === part.name);
    now.parts[at].description = description;
    // The sent levels have the number of a part, and a picture only what is
    // its own (14a).
    for (const level of first ? levels : []) {
      const all = picturesOf(level).filter(({ facts, parts = level.parts }) => facts && (parts.includes(at) || parts.includes(part.name)));
      for (const facts of new Set(all.map((own) => own.facts))) facts.noDescription -= 1;
    }
  }
  part.description = description;
  savedData = JSON.stringify(sent);
}

atServer = ({ data, svg, world, models, parts, state, go, drawMap }) => {
  // The new description of a part after a Save (29c), also on its box.
  const describe = (name, description) => {
    keepDescription(data, parts.get(name), description);
    drawMap(false);
    showSelection(svg, state.sel, state.view !== 'impact');
  };
  const { paths } = models.plain;
  // The edit of a description (29c, D526).
  world.edit = globalThis.{{NAME}}Editor?.({ element, describe }, data, () => go({ ...state }, { replace: true })) || world.edit;
  // The text of a file (`read.js`, 34a).
  world.read = globalThis.{{NAME}}Reader?.({ element, world, paths, put, codeHref });
  // The reasons of the changes (`why.js`), with functions that can start later.
  const late = (act) => (...all) => {
    finish();
    return act()(...all);
  };
  return globalThis.{{NAME}}Why?.({ element, append, actionButton, plural, svgNode, arrowHead, NO_ADDRESSES, noneHere, svg, world, paths,
    section: late(() => section), moreRows: late(() => moreRows), placeNode: late(() => placeNode), nameNode: late(() => nameNode), docText: late(() => docText),
    holdsPath: late(() => holdsPath), routeNumbers: late(() => routeNumbers), nearestApp: late(() => nearestApp), isFollowed: late(() => isFollowed), checkSection: late(() => checkSection),
    markBox: late(() => markBox), clearMarks: late(() => clearMarks), markRows: late(() => markRows), paintReach: late(() => paintReach),
    move: (next, how) => go({ ...state, ...next }, how) });
};

// The same button as in a local page in a file, from `/share.js`.
const startShare = (...place) => globalThis.{{NAME}}Share({ element, div, strong, actionButton, keep, dataText, utcMinute })(...place);
