// The limits of the map on the card (12e, "Not looked for here"; D186).

// The part of a file (12d), else the code part of its row, else of the nearest
// folder above it (12d); or null.
function ownerOf(path, { nodes, paths }, parts) {
  for (const { name, role, code } of parts.values()) if (role !== 'data' && code.path === path && code.line === null) return name;
  for (let up = path; ; up = up.replace(/\/?[^/]*$/, '')) {
    const node = nodes.get(up && paths.get(up));
    const part = node && (node.part || parts.get(node.carries));
    if (part && isCode(part)) return part.name;
    if (up === '') return null;
  }
}

// Part name → [{ text, places }] for each entry of `notLookedFor` with a
// place; `notLookedFor` is sorted by text.
function limitsOf(notLookedFor, model, parts) {
  const all = new Map();
  for (const item of notLookedFor) {
    const owner = item.place && ownerOf(item.place.path, model, parts);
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
