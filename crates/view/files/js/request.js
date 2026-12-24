// The picture of an App that follows a request (33a): open folders as
// frames, large and small items, rows, the words on the lines, and the
// quiet boxes of the other top folders. The places are of the tool (D91).

// The heights that the places do not repeat: a row, a quiet box.
const ROW_HEIGHT = 24;
const QUIET_HEIGHT = 42;

// The outline of a folder or a file, 14 × 11 px, as in the list.
function pathIcon(folder) {
  const paths = folder ? ['M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z', 'M0.5 4H13.5'] : ['M2.5 0.5H8L11.5 4V10.5H2.5Z'];
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' }, paths.map((d) => svgElement('path', { d })));
}

// A name with a quiet final `/`, after its icon.
function pathName(name, cls) {
  const folder = name.endsWith('/');
  return [pathIcon(folder), element('span', cls, folder ? [name.slice(0, -1), element('span', 'slash', '/')] : name, { title: name })];
}

// An open folder, or a small item. `look` is the one of `boxGroup`.
function itemGroup(place, part, look) {
  const frame = place.look === 'frame';
  const quiet = place.height === QUIET_HEIGHT;
  const label = partName(part);
  const words = [markWord('mark-word'), markWord('stale-word')];
  const text = place.text && element('span', 'item-text', withCode(place.text));
  const line = frame
    ? [pathName(place.name, 'label'), words, look.insideCount > 0 && insideButton(look.insideCount, look.open)]
    : [pathName(place.name, 'label'), words, text];
  return svgElement('g', boxAttributes(place, `box item ${frame ? 'open-folder' : 'small'}${quiet ? ' quiet-box' : ''}`, label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, frame ? 8 : 2.5) }),
    placedText({ width: place.width, height: frame ? 40 : place.height }, '', line),
    svgElement('title', {}, label),
  ]);
}

// The box of a top folder with no part in the picture (D759): the name and
// the reason of its row in the list.
function quietGroup(place, part, node) {
  return itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: node.part ? '' : node.why }, part, {});
}

// The quiet boxes of a level, as `{ part, x, y, width }`. A folder that is
// a part of another picture keeps the name of the part.
function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y]) => ({ part: model.nodes.get(model.folders.get(path)).key, x, y, width }));
}

// The files and the folders of a frame with no box of their own; a click
// on `+N more` opens the folder.
function rowNode(row, open) {
  const content = row.more ? actionButton('more-row', row.text, () => open(row.part))
    : element('div', 'frame-row', [pathName(row.text, 'row-name'), row.note && element('span', 'item-text', row.note)]);
  return svgElement('foreignObject', { x: row.x, y: row.y, width: row.width, height: ROW_HEIGHT }, content);
}

function wordNode(word) {
  return svgElement('text', { class: 'line-word', x: word.x, y: word.y }, word.text);
}

// The line of the request into the way in.
function requestNode({ path, arrow, word }) {
  return svgElement('g', { class: 'request' }, [
    svgElement('path', { class: 'path', d: path }),
    svgElement('path', { class: 'head', d: arrowHead(arrow) }),
    wordNode(word),
  ]);
}

// The top folders with a quiet box as parts of the page, each with its row
// of the list: the box, the row and the card say the same.
function quietParts(levels, model) {
  const { nodes } = model;
  return levels.flatMap((level) => quietPlaces(level.places, model).filter(({ part }) => !nodes.get(part).part).map(({ part: name }) => [name, {
    name, role: 'folder', word: 'folder', label: nodes.get(name).label, parent: level.open, quiet: nodes.get(name),
    facts: [], outputs: [], tags: [], entryPoints: [], pages: [], code: { path: `${name.slice(4)}/`, line: null },
  }]));
}

// The card of such a folder: its reason and its rows.
function quietSections(part, world) {
  const { why, children } = part.quiet;
  const rows = children.map((key) => {
    const node = world.nodes.get(key);
    return element('li', null, node.part ? partLink(node.part, 'inside-part', world.show)
      : [pathName(node.label, 'row-name'), node.why && element('span', 'item-text', node.why)]);
  });
  return [
    why && section('about', 'Why it has no part on the map', null, element('p', null, `${why}.`)),
    rows.length > 0 && section('inside-items', 'Inside', rows.length, [
      element('ul', 'inside-list rows', rows.slice(0, 30)),
      rows.length > 30 && element('p', 'inside-relations', `and ${rows.length - 30} more, in the list "Parts".`),
    ]),
  ];
}
