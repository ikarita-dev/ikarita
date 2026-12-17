// The drawing of one level (12b): the SVG with the group of the lines and
// the group of the boxes, from the places that the tool calculated. The
// page calculates no place and no route (D91).

// The key of a line: its two ends.
function lineKey(from, to) {
  return `${from}\n${to}`;
}

// The direct relation of a line of a level: `direct` is its index in
// `now.relations`, or null (14a).
function directOf(line, relations) {
  return line && line.direct !== null ? relations[line.direct] : null;
}

// The lines of one line of the level, with its look.
function lineGroup(place, line, parts, relations) {
  const from = parts.get(place.from);
  const to = parts.get(place.to);
  const exact = line ? line.exact : true;
  let title = `${from ? from.label : place.from} uses ${to ? to.label : place.to}`;
  if (place.removed) {
    title += ' — removed';
  } else {
    title += ` — ${exact ? 'exact' : 'approximate'}`;
    const how = line ? foundWords(line, directOf(line, relations)).split('`').join('') : '';
    if (how) title += `, ${how}`;
  }
  return svgElement('g', {
    class: exact ? 'line' : 'line approximate',
    'data-from': place.from,
    'data-to': place.to,
  }, [
    svgElement('title', {}, title),
    svgElement('path', { class: 'hit', d: place.path }),
    svgElement('path', { class: 'path', d: place.path }),
    svgElement('path', { class: 'head', d: arrowHead(place.arrow) }),
  ]);
}

// The number of parts inside a part, for its button `<n> inside ›`: the
// parts of now of its level, and in the change view the boxes of the
// bands `code` and `store` that the change view shows there (12b).
function insideOf(inner, all) {
  if (!inner) return 0;
  if (!all) return inner.data.facts.parts;
  return inner.places.boxes.filter((place) => place.band === 'code' || place.band === 'store').length;
}

// The folder that is the only content of a part, or null (D243): a click
// that opens the part goes through it.
function onlyFolder(name, levels, parts, all) {
  const inner = levels.get(name);
  const inside = inner ? inner.places.boxes.filter((place) => (place.band === 'code' || place.band === 'store') && (all || !place.changeOnly)) : [];
  const part = inside.length === 1 ? parts.get(inside[0].part) : null;
  return part && part.word === 'folder' && levels.has(part.name) ? part.name : null;
}

// The frame that a view draws, in the coordinates of the picture: its
// height is `frame.height` in the change view, else `frame.heightNow`.
function frameOf(places, all) {
  const frame = places.frame;
  if (!frame) return null;
  return { x: frame.x, y: frame.y, width: frame.width, height: all ? frame.height : frame.heightNow };
}

// Outside the change view, the places of now with their changes (D271).
function placesOf({ places }, all) {
  const now = !all && places.now;
  return now ? {
    ...places, ...now,
    boxes: places.boxes.filter((b) => !b.changeOnly).map((b) => ({ ...b, y: now.y[b.part] ?? b.y })),
    lines: places.lines.map((line, at) => ({ ...line, ...now.lines[at] })),
  } : places;
}

// The size of the picture that a view fits (12b, "The fit"; D171): the
// structure view and the impact view leave out the room at the right and
// at the bottom that only the change view takes.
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

// A text in a foreignObject of a place of the picture.
function placedText(place, cls, content) {
  const text = element('div', `text ${cls}`, content);
  text.style.width = `${place.width}px`;
  text.style.height = `${place.height}px`;
  return svgElement('foreignObject', { x: 0, y: 0, width: place.width, height: place.height }, text);
}

// The height of a path box (20b).
const PATH_HEIGHT = 34;

// The text of a path box: the repository, the label of a folder with its
// `/`, or the label of a part (20b, D267).
function pathLabel(item, parts, repository) {
  return item.name === null ? repository : parts.get(item.name).label;
}

// The frame, its head and the path boxes joined by the line "contains"
// (20b). The last path box selects the open part; each other goes to its
// picture, as the path in the bar does (D94).
function pathGroup(places, all, open, go, texts) {
  const frame = frameOf(places, all);
  const head = places.head;
  const at = head.text.lastIndexOf(' · ');
  const nodes = [
    svgElement('rect', { class: 'frame', ...frame }),
    svgElement('path', { class: 'contains', d: places.contains }),
    svgElement('g', { class: 'frame-head', transform: `translate(${head.x} ${head.y})` },
      placedText(head, '', [head.text.slice(0, at), element('span', 'quiet', head.text.slice(at))])),
  ];
  places.path.forEach((item, index) => {
    const last = index === places.path.length - 1;
    const next = places.path[index + 1];
    const middle = item.y + PATH_HEIGHT / 2;
    const text = texts[index];
    if (next) nodes.push(svgElement('path', { class: 'contains', d: `M${item.x + item.width} ${middle}H${next.x}` }));
    const attributes = { class: 'path-box', transform: `translate(${item.x} ${item.y})` };
    if (last && open !== null) {
      Object.assign(attributes, { class: 'box open-part path-box', role: 'button', tabindex: 0, 'aria-pressed': 'false', 'aria-label': text, 'data-label': text, 'data-part': open });
    } else if (!last) {
      Object.assign(attributes, { class: 'path-box crumb', 'aria-hidden': 'true' });
    }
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

// Draws the level in the SVG. `view` gives: the level, the parts by name
// (with the removed parts), the levels by open part, the relations of
// now, the view, the inside counts of the folders, and the actions `open`
// and `go`. Only the change view shows a box with `changeOnly` and a line
// with `removed` (12b, "The SVG").
function drawLevel(svg, view, entering) {
  const { level, parts, levels, relations } = view;
  const { data } = level;
  const all = view.view === 'change';
  const places = placesOf(level, all);
  // The line of the data at the same position as the line of the places
  // (14a): the two lists have the same length and order.
  const lines = svgElement('g', { class: 'lines' });
  places.lines.forEach((place, at) => {
    if (place.removed && !all) return;
    lines.appendChild(lineGroup(place, data.lines[at], parts, relations));
  });
  const shown = places.boxes.filter((place) => all || !place.changeOnly);
  shown.sort((a, b) => a.y - b.y || a.x - b.x);
  const boxes = svgElement('g', { class: 'boxes' });
  for (const place of shown) {
    const part = parts.get(place.part);
    if (!part) continue;
    const look = {
      outside: place.band === 'uses-level' || place.band === 'used-by-level',
      insideCount: insideOf(levels.get(place.part), all),
      open: () => view.open(place.part),
    };
    const group = part.folder ? folderGroup(place, part, {
      ...look,
      items: part.folder.items.map((name) => parts.get(name).label).join(', '),
      counts: all && view.counts.get(part.name),
    }) : boxGroup(place, part, look);
    if (look.insideCount > 0) {
      group.addEventListener('dblclick', () => view.open(place.part));
    }
    boxes.appendChild(group);
  }
  const path = pathGroup(places, all, data.open, view.go, view.texts);
  if (entering) {
    lines.classList.add('entering');
    boxes.classList.add('entering');
  }
  svg.setAttribute('class', `map view-${view.view}`);
  svg.replaceChildren(path, lines, boxes);
}

// The boxes and the lines of a part on the drawing.
function boxesOf(svg, name) {
  return [...svg.querySelectorAll('.box')].filter((box) => box.dataset.part === name);
}

function linesOf(svg, name) {
  return [...svg.querySelectorAll('.line')]
    .filter((line) => line.dataset.from === name || line.dataset.to === name);
}

// Draws the lines last, so that they are above the other lines; the boxes
// stay above each line.
function raiseLines(lines) {
  for (const line of lines) line.parentNode.appendChild(line);
}

// The look "under the pointer" of a part and of its lines (12b, D94).
function lightPart(svg, name, on) {
  for (const box of boxesOf(svg, name)) box.classList.toggle('lit', on);
  const lines = linesOf(svg, name);
  for (const line of lines) line.classList.toggle('lit', on);
  if (on) raiseLines(lines);
}

// The look of the selected part and of its lines (12b). In the impact
// view the lines of the selected part keep the look of their mark.
function showSelection(svg, name, lines) {
  for (const box of svg.querySelectorAll('.box')) {
    const chosen = box.dataset.part === name;
    box.classList.toggle('selected', chosen);
    box.setAttribute('aria-pressed', chosen ? 'true' : 'false');
  }
  const chosen = name === null || !lines ? [] : linesOf(svg, name);
  for (const line of svg.querySelectorAll('.line')) line.classList.toggle('chosen', chosen.includes(line));
  raiseLines(chosen);
}
