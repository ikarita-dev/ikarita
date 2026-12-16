// The limits of the map on the card (12e, "Not looked for here"; D186).

// The folder that a code part holds ('' is the root), or null: the folder
// of a crate, a Go module or package (12d); `a/b` for the Rust module
// `a/b.rs` or `a/b/mod.rs`; none for an inline module.
function heldFolder(part) {
  if (part.kind !== 'module') return partFolder(part).join('/');
  return part.code.line === null ? part.code.path.replace(/(\/mod)?\.rs$/, '') : null;
}

// The part of a place: the part of that file, else the part with the
// deepest folder that holds it; or null.
function ownerOf(place, parts) {
  let owner = null;
  let depth = -1;
  for (const part of parts.values()) {
    if (isDataStore(part)) continue;
    if (part.code.path === place.path && part.code.line === null) return part.name;
    const folder = heldFolder(part);
    if (folder === null || (folder !== '' && !place.path.startsWith(`${folder}/`))) continue;
    const d = folder === '' ? 0 : folder.split('/').length;
    if (d > depth) [owner, depth] = [part.name, d];
  }
  return owner;
}

// Part name → [{ text, places }] for each entry of `notLookedFor` with a
// place; `notLookedFor` is sorted by text.
function limitsOf(notLookedFor, parts) {
  const all = new Map();
  for (const item of notLookedFor) {
    const owner = item.place && ownerOf(item.place, parts);
    if (!owner) continue;
    const list = all.get(owner) || all.set(owner, []).get(owner);
    if (!list.length || list.at(-1).text !== item.text) list.push({ text: item.text, places: [] });
    list.at(-1).places.push(item.place);
  }
  return all;
}

function limitSection(limits, links) {
  return limits && section('limits', 'Not looked for here', null, element('ul', 'limit-list', limits.map(({ text, places }) => element('li', 'limit', [
    element('span', null, withCode(text)),
    element('div', 'places', places.map((place) => placeNode(links, place, false))),
  ]))));
}
