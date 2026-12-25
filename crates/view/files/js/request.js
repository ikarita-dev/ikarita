// The picture of an App that follows a request (33a), with the quiet boxes
// of the other top folders. The places are of the tool (D91).

// The heights that the places do not repeat: a row, a quiet box.
const ROW_HEIGHT = 24;
const QUIET_HEIGHT = 42;

// The outline of a folder or a file, 14 × 11 px, as in the list.
function pathIcon(folder) {
  const paths = folder ? ['M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z', 'M0.5 4H13.5'] : ['M2.5 0.5H8L11.5 4V10.5H2.5Z'];
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' }, paths.map((d) => svgElement('path', { d })));
}

// A name with a quiet final `/`, after its icon.
function pathName(name, cls, isFrame) {
  const folder = name.endsWith('/');
  // The title of a box is its own tooltip.
  return [pathIcon(folder || isFrame), element('span', cls, folder ? [name.slice(0, -1), element('span', 'slash', '/')] : name, cls === 'label' ? null : { title: name })];
}

// An open folder, or a small item. `look` is the one of `boxGroup`.
function itemGroup(place, part, look) {
  const frame = place.look === 'frame';
  const quiet = place.height === QUIET_HEIGHT;
  const label = partName(part);
  const head = [pathName(place.name, 'label', frame), markWord('mark-word'), markWord('stale-word')];
  const end = frame && !place.text ? look.insideCount > 0 && insideButton(look.insideCount, look.open)
    : place.text && element('span', 'item-text', withCode(place.text));
  return svgElement('g', boxAttributes(place, `box item ${frame ? 'open-folder' : 'small'}${quiet ? ' quiet-box' : ''}`, label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, frame ? 8 : 2.5) }),
    placedText({ width: place.width, height: frame ? 40 : place.height }, '',
      // What does not fit goes to a line that is not seen: the name is never cut for it (D789).
      frame || quiet ? [head, end] : element('div', 'item-line', [element('span', 'item-head', head), end])),
    svgElement('title', {}, label),
  ]);
}

// A quiet box (D759): the name and the reason of its row in the list, or
// how much is inside (D773).
function quietGroup(place, part, node) {
  return itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: place.inside || node.why }, part, {});
}

// The quiet boxes of a level; one that is a part of another picture keeps
// the name of the part.
function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y, inside]) => ({ part: model.nodes.get(model.paths.get(path)).key, x, y, width, inside }));
}

// A row of a frame; a click on `+N more` opens the folder.
function rowNode(row, open, holder) {
  const content = row.more ? actionButton('more-row', row.text, () => open(row.part))
    : element('div', 'frame-row', [pathName(row.text, 'row-name'), row.note && element('span', 'item-text', row.note)], { 'data-path': `${pathOf(holder)}/${row.text}` });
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
    name, role: 'folder', word: path.endsWith('/') ? 'folder' : 'file', label, parent, ...more,
    facts: [], outputs: [], tags: [], entryPoints: [], pages: [], code: { path, line: null },
  }];
}

// An open folder around the parts is a row of the list too: when the row
// carries a part (`src/` of a crate), the frame is the box of this part. The
// key of the row of a file starts with `/`.
function nameFrames({ folders, levels }, { nodes, paths }) {
  let open;
  const boxes = new Set(folders.map((folder) => folder.name));
  const named = (name) => (name === 'dir:.' ? open : name.startsWith('file:') ? `/${name.slice(5)}`
    : name.startsWith('dir:') && !boxes.has(name) ? nodes.get(paths.get(name.slice(4)))?.key ?? name : name);
  for (const { places, app } of levels.flatMap((level) => [level, level.changed || level].map(({ places: own }) => ({ places: own, app: level.open })))) {
    open = app;
    for (const row of [...places.rows || [], ...places.now?.rows || []]) row.part = named(row.part);
    const y = places.now?.y;
    for (const name of Object.keys(y || {})) y[named(name)] = y[name];
    for (const { boxes: all, lines } of [places, places.now || {}]) {
      for (const place of all || []) {
        if (place.look === 'frame') place.name ??= `${place.part.split(/[:/]/).pop()}/`;
        place.part = named(place.part);
      }
      if (places.flow) for (const line of lines || []) Object.assign(line, { from: named(line.from), to: named(line.to) });
    }
  }
}

// A large box of `src/` (33c): the kind with the words for whom it is there,
// the name, and one line for each fact.
function flowBox(place, part, look) {
  const label = partName(part);
  return svgElement('g', boxAttributes(place, 'box station', label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, 2.5) }),
    placedText(place, '', [
      element('div', 'l1', [markWord('mark-word'), element('span', 'kind', place.kind),
        place.aside ? element('span', 'aside-word', place.aside) : look.insideCount > 0 && insideButton(look.insideCount, look.open)]),
      element('div', 'label', pathName(place.name, 'label').slice(1)),
      markWord('stale-word'),
      (place.text || '').split('\n').map((line) => element('div', 'fact-line', line)),
    ]),
    svgElement('title', {}, label),
  ]);
}

// One line that several boxes share (33c, D833).
function sharedNode({ path, arrows, word }) {
  return svgElement('g', { class: 'request' }, [
    svgElement('path', { class: 'path', d: path }),
    arrows.map((arrow) => svgElement('path', { class: 'head', d: arrowHead(arrow) })),
    wordNode(word),
  ]);
}

// The folders of the pictures that are no part, each with its row of the
// list: the quiet ones, and the open one around the parts (D839).
function quietParts(levels, model) {
  const { nodes } = model;
  return levels.flatMap((level) => [...quietPlaces(level.places, model), ...level.places.boxes.filter((place) => place.look === 'frame' || /^(dir:|\/)/.test(place.part))]
    .filter(({ part }) => nodes.has(part) && !nodes.get(part).part)
    .map(({ part }) => folderPart(part, nodes.get(part).label, level.open, part.startsWith('dir:') ? `${part.slice(4)}/` : part.slice(1), { quiet: nodes.get(part) })));
}

// The change mark of a quiet box: its own sign, or one below it (12c).
function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return { ...CHANGE_MARKS[own], stale: false };
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE, stale: false } : null;
}
