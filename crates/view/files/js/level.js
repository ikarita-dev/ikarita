// The drawing of one level (12b) from the places of the tool: the page
// calculates no place and no route (D91).

// With more lines than this, a picture is a net: its lines at rest are
// faint, or not shown (12b).
const FULL_LINES = 40;

function lineKey(from, to) {
  return `${from}\n${to}`;
}

// `direct` of a line is its index in `now.relations`, or null (14a).
function directOf(line, relations) {
  return line && line.direct !== null ? relations[line.direct] : null;
}

// True for the part `holder` and for each part inside it; null holds all.
const isIn = (parts, name, holder) => name === holder || (parts.has(name) && isIn(parts, parts.get(name).parent, holder));

// True when a line or a relation is inside another line.
const isWithin = (parts, a, b) => isIn(parts, a.from, b.from) && isIn(parts, a.to, b.to);

// The folders at or inside the end of a line that the parts inside its start
// read (28a).
function folderReads(line, parts, relations) {
  return relations.flatMap((item) => item.found.filter((found) => found.fact === 'reads-folder' && isWithin(parts, item, line)));
}

function lineGroup(place, line, parts, relations) {
  const from = parts.get(place.from);
  const to = parts.get(place.to);
  const exact = line ? line.exact : true;
  let title = `${from ? from.label : place.from} uses ${to ? to.label : place.to}`;
  if (place.removed) {
    title += ' — removed';
  } else {
    title += ` — ${exact ? 'exact' : 'approximate'}`;
    const how = line ? foundWords(line, directOf(line, relations), folderReads(place, parts, relations)).split('`').join('') : '';
    if (how) title += `, ${how}`;
  }
  return svgElement('g', {
    class: `line${exact ? '' : ' approximate'}${place.quiet ? ' quiet-line' : ''}`,
    'data-from': place.from,
    'data-to': place.to,
  }, [
    svgElement('title', {}, title),
    svgElement('path', { class: 'hit', d: place.path }),
    svgElement('path', { class: 'path', d: place.path }),
    svgElement('path', { class: 'head', d: arrowHead(place.arrow) }),
  ]);
}

// Not the open folder around the parts (D839).
const insideBoxes = (level) => level.places.boxes.filter((place) => !place.band.endsWith('level') && !(place.look === 'frame' && (level.places.flow || !level.places.request)));

// `<n> inside ›`: the parts of now of its level, or the inside boxes that
// the change view shows (12b).
function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all || inner.places.request) return inner.data.facts.parts;
  return insideBoxes(inner).length;
}

// The folder that is the only content of a part, or null (D243): a click
// that opens the part goes through it.
function onlyFolder(name, levels, parts, all) {
  const inner = levels.get(name);
  const inside = inner ? insideBoxes(inner).filter((place) => all || !place.changeOnly) : [];
  const part = inside.length === 1 ? parts.get(inside[0].part) : null;
  return part?.word === 'folder' && levels.has(part.name) ? part.name : null;
}

// The frame of a view: `frame.height` in the change view, else
// `frame.heightNow`.
function frameOf(places, all) {
  const frame = places.frame;
  if (!frame) return null;
  return { x: frame.x, y: frame.y, width: frame.width, height: all ? frame.height : frame.heightNow };
}

// Outside the change view, the places of now with their changes (D271).
function placesOf({ places }, all) {
  const now = !all && places.now;
  // The picture of a request has all its places of now (33b).
  if (now && now.boxes) return { ...places, ...now };
  return now ? {
    ...places, ...now,
    boxes: places.boxes.filter((b) => !b.changeOnly).map((b) => ({ ...b, y: now.y[b.part] ?? b.y })),
    lines: places.lines.map((line, at) => ({ ...line, ...now.lines[at] })),
  } : places;
}

// Only the change view fits the room of its removed boxes (D171).
function pictureOf(places, all) {
  if (all) return { width: places.width, height: places.height };
  const extent = (only) => {
    const rects = [...places.path.map((item) => ({ ...item, height: PATH_HEIGHT })), ...places.boxes.filter((place) => !only || !place.changeOnly)];
    const frame = frameOf(places, !only);
    if (frame) rects.push(frame);
    return {
      right: Math.max(0, ...rects.map((rect) => rect.x + rect.width)),
      bottom: Math.max(0, ...rects.map((rect) => rect.y + rect.height)),
    };
  };
  const whole = extent(false);
  const now = extent(true);
  return {
    width: places.width - Math.max(0, whole.right - now.right),
    height: places.height - Math.max(0, whole.bottom - now.bottom),
  };
}

function placedText(place, cls, content) {
  const text = element('div', `text ${cls}`, content);
  text.style.width = `${place.width}px`;
  text.style.height = `${place.height}px`;
  return svgElement('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }, text);
}

// The height of a path box (20b).
const PATH_HEIGHT = 34;

// The repository, the label of a folder with its `/`, or the label of a
// part (20b, D267). An App of the root folder with the name of the
// repository and its own step shows its kind word (D436).
function pathLabel(item, parts, repository) {
  if (item.name === null) return repository;
  const part = parts.get(item.name);
  return item.name.endsWith(':.') && part.label === repository ? `${part.word} ${part.label}` : part.label;
}

// The frame, its head and the path boxes with the line "contains" (20b);
// a path box goes to its picture (D94).
function pathGroup(places, all, open, go, texts) {
  const frame = frameOf(places, all);
  const head = places.head;
  const at = head.text.lastIndexOf(' · ');
  const nodes = [
    svgElement('rect', { class: 'frame', rx: 14, ...frame }),
    svgElement('path', { class: 'contains', d: places.contains }),
    svgElement('g', { class: 'frame-head', 'data-at': `${head.x} ${head.y} ${frame ? frame.x + frame.width - head.width : 0}`, transform: `translate(${head.x} ${head.y})` },
      placedText(head, '', [head.text.slice(0, at), element('span', 'quiet', head.text.slice(at))])),
  ];
  places.path.forEach((item, index) => {
    const last = index === places.path.length - 1;
    const next = places.path[index + 1];
    const middle = item.y + PATH_HEIGHT / 2;
    const text = texts[index];
    if (next) nodes.push(svgElement('path', { class: 'contains', d: `M${item.x + item.width} ${middle}H${next.x}` }));
    let attributes = { class: 'path-box', transform: `translate(${item.x} ${item.y})` };
    if (last && open !== null) attributes = boxAttributes(item, 'box open-part path-box', text, open);
    else if (!last) attributes = { ...attributes, class: 'path-box crumb', 'aria-hidden': 'true' };
    const group = svgElement('g', attributes, [
      svgElement('rect', { class: 'shape', width: item.width, height: PATH_HEIGHT, rx: 2.5 }),
      placedText({ ...item, height: PATH_HEIGHT }, '', [element('div', 'l1', [markWord('mark-word'), element('span', 'label', text)]), markWord('stale-word')]),
      svgElement('title', {}, text),
    ]);
    if (!last) group.addEventListener('click', () => go(item.name));
    nodes.push(group);
  });
  return svgElement('g', { class: 'path-row' }, nodes);
}

// Only the change view shows a box with `changeOnly` and a line with
// `removed` (12b).
function drawLevel(svg, view, entering) {
  const { level, parts, levels, relations } = view;
  const { data } = level;
  const all = view.view === 'change';
  const places = placesOf(level, all);
  // The lines of the data and of the places have the same order (14a).
  const lines = svgElement('g', { class: 'lines' });
  places.lines.forEach((place, at) => {
    // A line to a box that `+N more` hides has no route (33c).
    if (!place.path || (place.removed && !all)) return;
    lines.appendChild(lineGroup(place, data.lines[at], parts, relations));
  });
  const shown = places.boxes.filter((place) => all || !place.changeOnly);
  shown.sort((a, b) => a.y - b.y || a.x - b.x);
  const boxes = svgElement('g', { class: 'boxes' });
  const frames = svgElement('g', { class: 'frames' });
  const readers = userReaders(parts, relations, new Set(shown.map((place) => place.part)));
  for (const place of shown) {
    const part = parts.get(place.part);
    if (!part) continue;
    const look = {
      outside: place.band.endsWith('level'),
      insideCount: place.part === data.open ? 0 : insideOf(levels.get(place.part), all),
      open: () => view.open(place.part),
      readers: readers.get(place.part),
      routes: place.kind === 'routes' && view.routes,
    };
    if (place.look && place.look !== 'large') {
      (place.look === 'frame' ? frames : boxes).appendChild(itemGroup(place, part, look));
      continue;
    }
    const group = place.kind ? flowBox(place, part, look) : part.folder ? folderGroup(place, part, {
      ...look,
      items: part.folder.items.map((name) => parts.get(name).label).join(', '),
      counts: all && view.counts.get(part.name),
    }) : boxGroup(place, { ...part, label: place.name || part.label, line: place.text, chosen: !place.look && places.request }, look);
    boxes.appendChild(group);
  }
  for (const place of quietPlaces(places, view.model)) boxes.appendChild(quietGroup(place, parts.get(place.part), view.model.nodes.get(place.part)));
  const words = svgElement('g', { class: 'words' }, [
    places.request && requestNode(places.request),
    places.flow && [places.flow.shared.map(requestNode), places.flow.captions.map(wordNode)],
    places.lines.filter((line) => line.word && !line.quiet && (all || !line.removed)).map((line) => filled(wordNode(line.word), { 'data-from': line.from, 'data-to': line.to })),
    (places.rows || []).map((row) => {
      const node = rowNode(row, places.flow ? view.unfold : view.open, parts.get(row.part));
      if (row.more) node.firstChild.dataset.part = row.part;
      return node;
    }),
  ]);
  const path = pathGroup(places, all, data.open, view.go, view.texts);
  if (entering) {
    lines.classList.add('entering');
    boxes.classList.add('entering');
  }
  const full = lines.childNodes.length > FULL_LINES;
  const isRequest = places.request || places.flow;
  svg.setAttribute('class', `map view-${view.view}${places.request ? ' has-request' : ''}${places.flow ? ' has-flow' : ''}${full ? (isRequest ? ' many-pairs' : ' many-lines') : ''}`);
  svg.replaceChildren(path, frames, lines, words, boxes);
}

function boxesOf(svg, name) {
  return [...svg.querySelectorAll('.box')].filter((box) => box.dataset.part === name);
}

function linesOf(svg, name) {
  return [...svg.querySelectorAll('.line')]
    .filter((line) => line.dataset.from === name || line.dataset.to === name);
}

// Last in their group, the lines are above the other lines and under the
// boxes.
function raiseLines(lines) {
  for (const line of lines) line.parentNode.appendChild(line);
}

// With a line under the pointer or of the selected part, a picture with
// many lines shows only these lines (12b).
function markOnePart(svg) {
  svg.classList.toggle('one-part', svg.querySelector('.line.lit, .line.chosen') !== null);
}

// The look "under the pointer" of a part and of its lines (12b, D94); of a
// marked box in the impact view, its ways to the selected part (12c). The
// box with the focus of the keyboard has it when the pointer leaves.
function lightPart(svg, name, on, impact) {
  for (const node of svg.querySelectorAll('.box.lit, .line.lit')) node.classList.remove('lit');
  const kept = on ? null : svg.querySelector('.box:focus-visible');
  const part = kept ? kept.dataset.part : on && name;
  const way = part && impact?.boxes.has(part) ? wayTo(impact, part) : null;
  svg.classList.toggle('shows-way', way !== null);
  if (part) {
    for (const box of svg.querySelectorAll('.box')) if (way ? way.boxes.has(box.dataset.part) : box.dataset.part === part) box.classList.add('lit');
    const lines = way ? [...svg.querySelectorAll('.line')].filter((line) => way.lines.has(lineKey(line.dataset.from, line.dataset.to))) : linesOf(svg, part);
    for (const line of lines) line.classList.add('lit');
    raiseLines(lines);
  }
  markOnePart(svg);
}

// The selected part and its lines (12b). In the impact view its lines keep
// the look of their mark.
function showSelection(svg, name, lines) {
  for (const box of svg.querySelectorAll('.box')) {
    const chosen = box.dataset.part === name;
    box.classList.toggle('selected', chosen);
    box.setAttribute('aria-pressed', chosen);
  }
  const chosen = name === null || !lines ? [] : linesOf(svg, name);
  for (const line of svg.querySelectorAll('.line')) line.classList.toggle('chosen', chosen.includes(line));
  raiseLines(chosen);
  markOnePart(svg);
}
