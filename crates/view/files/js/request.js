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
// the reason of its row in the list, or how much is inside (D773).
function quietGroup(place, part, node) {
  return itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: place.inside || node.why }, part, {});
}

// The quiet boxes of a level, as `{ part, x, y, width }`. A folder that is
// a part of another picture keeps the name of the part.
function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y, inside]) => ({ part: model.nodes.get(model.paths.get(path)).key, x, y, width, inside }));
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

// A folder as a part of the page (20a).
function folderPart(name, label, parent, path, more) {
  return [name, {
    name, role: 'folder', word: 'folder', label, parent, ...more,
    facts: [], outputs: [], tags: [], entryPoints: [], pages: [], code: { path, line: null },
  }];
}

// The top folders with a quiet box, each with its row of the list: the box,
// the row and the card say the same.
function quietParts(levels, model) {
  const { nodes } = model;
  return levels.flatMap((level) => quietPlaces(level.places, model).filter(({ part }) => !nodes.get(part).part)
    .map(({ part }) => folderPart(part, nodes.get(part).label, level.open, `${part.slice(4)}/`, { quiet: nodes.get(part) })));
}

// The mark of a quiet box in the change view: its own sign, or a sign below
// it (12c).
function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return { ...CHANGE_MARKS[own], stale: false };
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE, stale: false } : null;
}
