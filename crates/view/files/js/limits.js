// The limits of the map on the card (12e, "Not looked for here"; D186).

const folderOf = (file) => file.split('/').slice(0, -1);

// The stable name is the folder of the code: a Go module, not a crate (02d).
function isFolderPart(part) {
  const key = part.name.slice(part.name.indexOf(':') + 1);
  return key === (folderOf(part.code.path).join('/') || '.');
}

// As names (empty: the root): of the stable name, else above the last
// `src` of the code, else above `config` of a Rails app (D429), else of
// the code (04a).
function partFolder(part) {
  const folder = folderOf(part.code.path);
  if (isFolderPart(part)) return folder;
  if (/(^|\/)config\/application\.rb$/.test(part.code.path)) return folder.slice(0, -1);
  const src = folder.lastIndexOf('src');
  return src === -1 ? folder : folder.slice(0, src);
}

// The folder of a code part ('' is the root), or null (12d): `a/b` for
// the module `a/b.rs` or `a/b/mod.rs`.
function heldFolder(part) {
  if (part.role === 'app' || isFolderPart(part)) return partFolder(part).join('/');
  return part.code.line === null ? part.code.path.replace(/(\/mod)?\.rs$/, '') : null;
}

// The part of that file, else the part with the deepest folder that holds
// it; or null.
function ownerOf(place, parts) {
  let owner = null;
  let depth = -1;
  for (const part of parts.values()) {
    if (!isCode(part)) continue;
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
