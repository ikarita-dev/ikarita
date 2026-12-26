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
    : place.text && element('span', `item-text${place.text[0] === '/' ? ' address' : ''}`, withCode(place.text));
  return svgElement('g', boxAttributes(place, `box item ${frame ? 'open-folder' : 'small'}${quiet ? ' quiet-box' : ''}`, label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, frame ? 8 : 2.5) }),
    placedText({ width: place.width, height: frame ? 40 : place.height }, '',
      // What does not fit goes to a line that is not seen: the name is never cut for it (D789).
      frame || quiet ? [head, end] : element('div', 'item-line', [element('span', 'item-head', head), end])),
    svgElement('title', {}, place.more ? `${label}: ${place.more}` : label),
  ]);
}

// A quiet box (D759): the name and the reason of its row in the list, or
// how much is inside (D773). The title has the complete reason (D874).
function quietGroup(place, part, node) {
  return itemGroup({ ...place, look: 'small', height: QUIET_HEIGHT, name: node.label, text: place.inside || node.why, more: node.why }, part, {});
}

// The quiet boxes of a level; one that is a part of another picture keeps
// the name of the part.
function quietPlaces(places, model) {
  const { width, boxes } = places.quiet || { boxes: [] };
  return boxes.map(([path, x, y, inside]) => ({ part: model.nodes.get(model.paths.get(path)).key, x, y, width, inside }));
}

// The pictures of a level: the first one, the one of the view Change and the
// one with each helper (33c).
const picturesOf = (level) => [level, level.changed, level.full].filter(Boolean);

// True when `+N more` hides the selected part or a direct neighbour of it.
function needsAll({ places, full }, sel) {
  const shown = new Set(places.boxes.map((place) => place.part));
  const isHidden = (name) => !shown.has(name);
  return full.places.boxes.some((place) => place.part === sel && isHidden(sel))
    || full.places.lines.some((line) => (line.from === sel && isHidden(line.to)) || (line.to === sel && isHidden(line.from)));
}

// The picture of each level in a view: a level can have its own one for the
// view Change (33a), and one with each helper (33c).
function makePictures(levels) {
  const all = new Map(levels.map((level) => [level.open ?? '', level]));
  // The App whose `+N more` of the helpers the person opened.
  let unfolded = null;
  return {
    has: (open) => all.has(open),
    of(open, view, sel = null) {
      const level = all.get(open ?? '');
      if (level && level.full && (unfolded === open || (view === 'impact' && needsAll(level, sel)))) return { open: level.open, ...level.full };
      return level && view === 'change' && level.changed ? { open: level.open, ...level.changed } : level;
    },
    // True when `+N more` of this folder is the one of the helpers: the
    // picture with each helper does not have it.
    opensAll(open, folder) {
      const { full } = all.get(open ?? '');
      return Boolean(full) && !(full.places.rows || []).some((row) => row.more && row.part === folder);
    },
    showAll: (open) => { unfolded = open; },
  };
}

// A row of a frame; a click on `+N more` opens the folder, in the list for a
// folder with no picture of its own, and for the helpers in the picture (33c).
function rowNode(row, open, holder) {
  const content = row.more ? actionButton('more-row', row.text, () => open(row.part))
    : element('div', 'frame-row', [pathName(row.text, 'row-name'), row.note && element('span', 'item-text', row.note)], { 'data-path': `${pathOf(holder)}/${row.text}` });
  return svgElement('foreignObject', { x: row.x, y: row.y, width: row.width, height: ROW_HEIGHT }, content);
}

function wordNode(word) {
  return svgElement('text', { class: 'line-word', x: word.x, y: word.y }, word.text);
}

// The lines of the request: into the way in, then into each other box whose
// files declare URLs too.
const requestLines = ({ request }) => (request ? [request, ...(request.others || [])] : []);

// The line of the request into the way in, or one line that several boxes
// share (33c, D833).
function requestNode({ part, path, arrow, arrows = [arrow], word }) {
  return svgElement('g', { class: arrow ? 'request' : 'request shared', ...(part && { 'data-part': part }) }, [
    svgElement('path', { class: 'path', d: path }),
    arrows.map((own) => svgElement('path', { class: 'head', d: arrowHead(own) })),
    wordNode(word),
  ]);
}

// A folder as a part of the page (20a).
function folderPart(name, label, parent, path, more) {
  return [name, {
    name, role: 'folder', word: label.endsWith('/') ? 'folder' : 'file', label, parent, ...more,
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
  for (const level of levels) for (const { places } of picturesOf(level)) {
    open = level.open;
    const y = places.now?.y;
    for (const name of Object.keys(y || {})) y[named(name)] = y[name];
    for (const { boxes: all, lines, rows } of [places, places.now || {}]) {
      for (const row of places.flow ? rows || [] : []) row.part = named(row.part);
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
  const lines = (place.text || '').split('\n');
  const label = partName(part);
  return svgElement('g', boxAttributes(place, 'box station flow', label, part.name), [
    svgElement('path', { class: 'shape', d: roundedRectangle(place.width, place.height, 2.5) }),
    placedText(place, '', [
      element('div', 'l1', [markWord('mark-word'), element('span', 'kind', place.kind),
        place.aside ? element('span', 'aside-word', place.aside) : look.insideCount > 0 && insideButton(look.insideCount, look.open)]),
      element('div', 'label', pathName(place.name, 'label').slice(1)),
      markWord('stale-word'),
      lines.map((line, at) => element('div', 'fact-line', at === 0 && look.routes ? markButton(line, look.routes, 'Show all routes') : line)),
    ]),
    svgElement('title', {}, label),
  ]);
}

// The folders of the pictures that are no part, each with its row of the
// list: the quiet ones, and the open one around the parts (D839). The list
// of a very large repository counts its files with no part: such a file has
// no row, and its box is still there.
function quietParts(levels, model) {
  const rowOf = ({ part, name }) => model.nodes.get(part) || (part[0] === '/' && { label: name, why: '', title: '', sign: '', children: [], keys: [part] });
  const isFolder = (place) => place.look === 'frame' || /^(dir:|\/)/.test(place.part);
  return levels.flatMap((level) => picturesOf(level)
    .flatMap(({ places }) => [...quietPlaces(places, model), ...places.boxes.filter(isFolder)])
    .map((place) => ({ part: place.part, row: rowOf(place) }))
    .filter(({ row }) => row && !row.part)
    .map(({ part, row }) => folderPart(part, row.label, level.open, part.startsWith('dir:') ? `${part.slice(4)}/` : part.slice(1), { quiet: row })));
}

// The change mark of a quiet box: its own sign, or one below it (12c).
function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return { ...CHANGE_MARKS[own], stale: false };
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE, stale: false } : null;
}
