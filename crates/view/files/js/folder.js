// The folder box and the section `Inside` of its card (20b, "The folder
// box", "The card of a folder"; D255). A folder is not a part: the page
// gives it the role `folder`, and the map gives it no description (D52).

// The inside counts of a folder with a mark in the change view (20a): each
// count that is not 0, with its sign and its colour.
function insideCounts(counts) {
  return SUMMARY.slice(0, 3).filter(([key]) => counts[key] > 0)
    .map(([key, cls, sign, word]) => [element('span', cls, `${sign}${counts[key]} ${word}`), ' · ']);
}

// One folder box. `look` is { insideCount, open, items (the labels of its
// items), counts (the inside counts, or null) }.
function folderGroup(place, part, look) {
  const { width: w } = place;
  const label = `folder ${part.label}, ${look.insideCount} inside`;
  return svgElement('g', {
    class: 'box folder',
    transform: `translate(${place.x} ${place.y})`,
    role: 'button',
    tabindex: 0,
    'aria-pressed': 'false',
    'aria-label': label,
    'data-label': label,
    'data-part': part.name,
  }, [
    svgElement('path', { class: 'shape', d: roundedRectangle(w, place.height, 2.5) }),
    svgElement('path', { class: 'shape-extra', d: `M0 10H${0.36 * w}L${0.36 * w + 10} 0` }),
    placedText(place, '', [
      element('div', 'l1', [markWord('mark-word'), kindNodes(part)]),
      element('div', 'label', part.label),
      element('div', 'summary', [look.counts && insideCounts(look.counts), look.items]),
      markWord('stale-word'),
      element('div', 'l4', [element('span', 'badges'), insideButton(look.insideCount, look.open)]),
    ]),
    svgElement('title', {}, `folder ${part.label}`),
  ]);
}

// `Inside` of the card of a folder: each item as a link, by label, and the
// number of relations between the parts inside.
function insideSection(part, world) {
  const items = part.folder.items.map((name) => world.parts.get(name)).sort((a, b) => codeOrder(a.label, b.label));
  const count = part.folder.relations;
  return section('inside-items', 'Inside', items.length, [
    element('ul', 'inside-list', items.map((item) => element('li', null, partLink(item, 'inside-part', world.show)))),
    count > 0 && element('p', 'inside-relations', `${plural(count, 'relation', 'relations')} between the parts inside.`),
  ]);
}
