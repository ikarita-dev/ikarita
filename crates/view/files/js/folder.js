// The folder box and the section `Inside` of its card (20b, D255). The
// page gives a folder the role `folder`; it has no description (D52).

// The counts of a folder in the change view (20a): each one that is not
// 0, with its sign and its colour.
function insideCounts(counts) {
  return SUMMARY.slice(0, 3).filter((key) => counts[key] > 0).map((key) => [countNode(counts, key, ''), ' · ']);
}

// `look` is { insideCount, open, items (the labels), counts (or null) }.
function folderGroup(place, part, look) {
  const { width: w } = place;
  const label = `folder ${part.label}, ${look.insideCount} inside`;
  return svgNode('g', boxAttributes(place, 'box folder', label, part.name), [
    boxShape(place),
    pathNode('shape-extra', `M0 10H${0.36 * w}L${0.36 * w + 10} 0`),
    placedText(place, '', [
      div('l1', kindNodes(part)),
      div('label', part.label),
      div('summary', [look.counts && insideCounts(look.counts), look.items]),
      div('l4', [span('badges'), insideButton(look)]),
    ]),
    svgNode('title', {}, `folder ${part.label}`),
  ]);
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
