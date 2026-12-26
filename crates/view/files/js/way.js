// The way of an address on the picture of its App (35a): the same boxes at
// the same places. Only the way is strong, and it has the real names.

// `reads books, loans`; with more than 3 names, or with no room for them,
// only their number.
function tableWords(word, names, room) {
  const text = `${word} ${names.join(', ')}`;
  return names.length > 3 || text.length > room ? `${word} ${plural(names.length, 'table')}` : text;
}

// What each box says: the numbers of its steps, its files and its tables.
// `hidden` are the files with no box, each with the frame around it.
function wayBoxes(svg, way, places, world) {
  const boxes = [...svg.querySelectorAll('.box:not(.path-box)')].map((box) => ({ box, part: world.parts.get(box.dataset.part), steps: new Set(), kinds: new Set(), files: [], names: {}, calls: new Set() })).filter(({ part }) => part);
  // A box before the open folder around it: the name of a module is no path.
  const isFrame = ({ box }) => box.matches('.open-folder');
  const holders = boxes.filter(({ part }) => part.role !== 'data' && part.role !== 'outside').sort((a, b) => isFrame(a) - isFrame(b) || pathOf(b.part).length - pathOf(a.part).length);
  const hidden = [];
  // The lines that say the use of the store of the tables.
  const hasTables = (part) => part?.role === 'data' && (chooser(part) || places.boxes.some((place) => place.part === part.name && /^\d+ tables?$/.test(place.text)));
  const asks = places.lines.filter(({ word, quiet, to }) => word && !quiet && hasTables(world.parts.get(to)));
  for (const { kind, uses, number, names = [] } of way.items) {
    const tables = kind === 'reads' || kind === 'writes';
    const add = (own, name) => {
      own.steps.add(number);
      if (tables) (own.names[kind] ||= new Set()).add(name);
    };
    for (const { path, name, joins } of uses) {
      const own = holders.find(({ part }) => holdsPath(part, world)(path));
      if (own && isFrame(own)) hidden.push({ frame: own, path, number });
      else if (own) {
        if (!own.files.includes(path)) own.files.push(path);
        own.kinds.add(joins ? 'joins' : kind);
        if (kind === 'calls') own.calls.add(name);
        add(own, name);
      }
    }
    for (const own of boxes) {
      const is = own.part.name;
      // An open folder asks only with a query of its own files.
      own.asks ||= asks.some(({ from }) => from === is) && (isFrame(own) ? tables ? uses.map(({ path }) => path) : [] : [...way.reached.keys()]).some(holdsPath(own.part, world));
      for (const { name } of names) if (tables ? own.asks || asks.some(({ to }) => to === is) : name === is) add(own, name);
    }
  }
  return { on: boxes.filter(({ steps }) => steps.size > 0), hidden };
}

const wayNumbers = (steps) => element('span', 'way-number', [...steps].join(' '));

// The words of a box: the address, the function or the file, the tables.
// `keep` says how important each one is.
function boxWords({ box, files, names, kinds, asks }, way, title, room) {
  const [file, ...more] = files.map(fileName);
  const sends = ['routes', 'joins', 'start'].some((kind) => kinds.has(kind));
  const isNamed = box.querySelector('.label').textContent === file;
  return [
    { keep: 3, text: sends && title },
    { keep: 1, text: kinds.has('code') && way.answer.name },
    { keep: 0, text: !kinds.has('code') && !isNamed && (sends || !asks) && file && `${file}${more.length > 0 ? ` +${more.length}` : ''}` },
    ...Object.entries(names).map(([kind, own]) => ({ keep: 2, text: tableWords(kind, [...own], room) })),
  ].filter(({ text }) => text);
}

// The name of a box, then its words.
function paintBox(own, way, title) {
  const { box, steps, files, kinds } = own;
  const [icon, line, top, label] = ['.item-head .icon, .quiet-box .icon', '.item-line', '.l1', '.l2, .label'].map((cls) => box.querySelector(cls));
  const room = box.querySelector('foreignObject').width.baseVal.value / 6.7 - 4;
  const words = boxWords(own, way, title, room);
  box.classList.add('on-way');
  if (icon && !top) icon.replaceWith(wayNumbers(steps));
  if (line) {
    line.querySelector('.item-text')?.remove();
    // What does not fit is not there: the name of the box stays complete.
    if (files.length > 0) line.append(element('span', 'item-text', words[0]?.text));
  } else if (top) {
    top.prepend(wayNumbers(steps));
    for (const old of box.querySelectorAll('.summary, .fact-line')) old.remove();
    const rows = element('div', 'summary way-lines', words.map(({ text }) => element('div', null, text)));
    label.after(rows);
    // A box keeps its size: the least important words go when they do not
    // fit. A person must see that it writes too.
    const text = box.querySelector('.text');
    const isFull = () => rows.offsetTop + rows.offsetHeight > text.offsetTop + text.offsetHeight;
    const drops = words.map(({ keep: rank }, at) => ({ rank, row: rows.children[at] })).sort((a, b) => b.rank - a.rank);
    while (drops.length > 0 && isFull()) {
      const last = drops.pop();
      if (last.rank === 2 && drops.at(-1)?.rank === 2) drops.at(-1).row.textContent = tableWords('reads and writes', [...new Set(Object.values(own.names).flatMap((names) => [...names]))], room);
      last.row.remove();
    }
  }
  sayBox(box, `, step ${[...steps].join(' and ')} of this address${words[0] ? `: ${words.map(({ text }) => text).join(', ')}` : ''}`);
}

// The files that the picture has no box for: the row of the file or of its
// folder, else the row `+n more`, says the name.
function paintHidden(svg, hidden) {
  const rows = new Map();
  for (const { frame, path, number } of hidden) {
    const row = [...svg.querySelectorAll('.frame-row')].find(({ dataset: { path: own } }) => path === own || (own.endsWith('/') && path.startsWith(own)))
      || svg.querySelector(`.more-row[data-part="${CSS.escape(frame.part.name)}"]`);
    if (!row) continue;
    if (!rows.has(row)) rows.set(row, { steps: new Set(), paths: new Set(), inside: path.slice(pathOf(frame.part).length + 1) });
    rows.get(row).steps.add(number);
    rows.get(row).paths.add(path);
  }
  for (const [row, { steps, paths, inside }] of rows) {
    const name = inside.length * 7 > row.parentNode.width.baseVal.value - 42 ? fileName(inside) : inside;
    row.classList.add('on-way');
    row.replaceChildren(wayNumbers(steps), element('span', 'row-name', `${name}${paths.size > 1 ? ` +${paths.size - 1}` : ''}`, { title: [...paths].join('\n') }));
  }
}

// The parts of a line that several boxes share (33c) which join boxes of the
// way. `lit` says if a point is at the side of such a box.
function sharedWay({ path, arrows }, lit) {
  const starts = [...path.matchAll(/M([\d.]+) ([\d.]+)H([\d.]+)/g)].map((found) => found.slice(1).map(Number));
  const lane = starts[0][2];
  const from = starts.filter(([x, y]) => x < lane && lit(x, y));
  const to = arrows.filter(({ x, y }) => lit(x, y));
  if (from.length === 0 || to.length === 0) return null;
  const heights = [...from.map(([, y]) => y), ...to.map(({ y }) => y)];
  return { to, path: [
    ...from.map(([x, y]) => `M${x} ${y}H${lane}`),
    `M${lane} ${Math.min(...heights)}V${Math.max(...heights)}`,
    ...to.map(({ x, y }) => `M${lane} ${y}H${x - 7}`),
  ].join('') };
}

// The request comes in at the first box of the picture, also when another
// file has the address. Then the shared lines, only between strong boxes.
function paintFlow(svg, { boxes: all, request, flow }, says, world) {
  if (!flow) return;
  const node = ({ part }) => svg.querySelector(`.box:not(.path-box)[data-part="${CSS.escape(part)}"]`);
  const boxes = all.filter(node);
  const at = (x, y) => ({ x: left, y: top, width, height }) => (x === left || x === left + width) && y >= top && y <= top + height;
  const wayIn = request && boxes.filter(({ look }) => look !== 'frame').find(at(request.arrow.x, request.arrow.y));
  if (wayIn) {
    const around = ({ look, x, y, width, height }) => look === 'frame' && wayIn.x >= x && wayIn.x < x + width && wayIn.y >= y && wayIn.y < y + height;
    for (const place of [wayIn, ...boxes.filter(around)]) node(place).classList.add('on-way');
  }
  const strong = boxes.filter((place) => node(place).classList.contains('on-way'));
  [...svg.querySelectorAll('.shared')].forEach((group, index) => {
    const own = sharedWay(flow.shared[index], (x, y) => strong.some(at(x, y)));
    group.classList.toggle('off-way', !own);
    if (!own) return;
    group.querySelector('.path').setAttribute('d', own.path);
    const ends = strong.filter((place) => own.to.some(({ x, y }) => at(x, y)(place))).map(({ part }) => isSureLine(null, part, says, world));
    group.classList.toggle('approximate', ends.includes(false) && !ends.includes(true));
    group.querySelectorAll('.head').forEach((head, number) => { head.style.display = own.to.includes(flow.shared[index].arrows[number]) ? '' : 'none'; });
  });
}

// Each use of a step with its file, and false when the step says `Perhaps`.
const waySays = ({ items }) => items.filter(({ kind }) => kind !== 'start').flatMap(({ kind, uses, to, names }) => uses.map(({ path, name, sure }) => ({ kind, path: to || path, name, sure: (kind === 'asks' ? names[0].sure : sure) !== false })));

const ASKS = ['reads', 'writes', 'open'];

// True when one step that uses a line is sure, false when each one says
// `Perhaps`, null when no step names it.
function isSureLine(from, to, says, world) {
  const [start, end] = [from, to].map((name) => world.parts.get(name));
  const isStore = end.role === 'data';
  let own = says.filter(({ kind, path, name }) => (end.role === 'outside' ? kind === 'calls' && name === to : isStore ? ASKS.includes(kind) : holdsPath(end, world)(path)));
  const near = own.filter(({ path }) => start && holdsPath(start, world)(path));
  if ((isStore || end.role === 'outside') && near.length > 0) own = near;
  return own.length > 0 ? own.some(({ sure }) => sure) : null;
}

// `title` is the address in the words of its row. The boxes of the way, for
// the camera.
function paintWay(svg, way, title, places, world) {
  const { on, hidden } = wayBoxes(svg, way, places, world);
  svg.classList.add('follows');
  for (const own of on) paintBox(own, way, title);
  paintHidden(svg, hidden);
  const says = waySays(way);
  paintFlow(svg, places, says, world);
  for (const box of svg.querySelectorAll('.open-folder')) if (way.items.some(({ uses }) => uses.some(({ path }) => holdsPath(world.parts.get(box.dataset.part), world)(path)))) box.classList.add('on-way');
  const frames = new Set([...svg.querySelectorAll('.open-folder')].map((box) => box.dataset.part));
  const names = new Set([...svg.querySelectorAll('.box.on-way')].map((box) => box.dataset.part));
  // A box that has only the routes sends the address to its code, or with no
  // code to its page.
  const sends = on.find(({ kinds }) => kinds.has('routes') && kinds.size === 1)?.part.name;
  const target = way.items.find(({ kind, uses }) => (kind === 'code' || kind === 'page') && uses.length > 0);
  // An open folder asks a store only with a query of its own files. Its line
  // stays when no other box shows its own one: the way must be connected.
  const asksFrom = (from, to) => world.parts.get(to).role !== 'data' || says.some(({ kind, path }) => ASKS.includes(kind) && holdsPath(world.parts.get(from), world)(path));
  const lines = [...svg.querySelectorAll('.line:not(.quiet-line)')];
  for (const node of svg.querySelectorAll('.line, .line-word[data-to]')) {
    const { from, to } = node.dataset;
    // A quiet line shows which box calls a service.
    if (node.matches('.quiet-line') && !on.some(({ part, calls }) => part.name === from && calls.has(to))) continue;
    if (!names.has(from) || !names.has(to) || (from === sends && !(target && holdsPath(world.parts.get(to), world)(target.uses[0].path)))) continue;
    if (frames.has(from) && asksFrom(from, to) === false && lines.some(({ dataset: other }) => other.to === to && names.has(other.from) && asksFrom(other.from, to))) continue;
    node.classList.add('on-way');
    const isSure = node.matches('.line') ? isSureLine(from, to, says, world) : null;
    if (isSure !== null) {
      node.classList.toggle('approximate', !isSure);
      const said = node.querySelector('title');
      said.textContent = said.textContent.replace(/ — (exact|approximate)/, isSure ? '' : ' — perhaps');
    }
    const [use, ...other] = node.matches('.line-word') ? Object.keys(on.find(({ part }) => part.role === 'data' && part.name === to)?.names || {}) : [];
    if (!use || other.length > 0) continue;
    // A word at the left of its line ends at the same point as before.
    const line = svg.querySelector(`.line[data-from="${CSS.escape(from)}"][data-to="${CSS.escape(to)}"] .path`);
    const { x, width } = node.getBBox();
    node.textContent = use;
    if (x + width <= line.getBBox().x + 2) node.setAttribute('x', x + width - node.getBBox().width);
  }
  // The request goes to a box that is not on the way: the proxy (33g), or the
  // routes of a plugin when the address is in the main file. A plugin whose
  // tables only are on the way does not get the request.
  const requests = svg.querySelectorAll('.request:not(.shared)');
  const sentBy = way.items.filter(({ kind }) => kind === 'routes').flatMap(({ uses }) => uses.map(({ path }) => path));
  requestLines(places).forEach(({ arrow }, index) => {
    const ends = places.boxes.filter(({ look, x, y, height }) => (index > 0 || look !== 'frame') && x === arrow.x && arrow.y >= y && arrow.y <= y + height).map(({ part }) => part);
    const isOff = index > 0 ? !ends.some((name) => sentBy.some(holdsPath(world.parts.get(name), world)))
      : [...svg.querySelectorAll('.box:not(.path-box, .on-way)')].some((box) => ends.includes(box.dataset.part));
    requests[index].classList.toggle('off-way', isOff);
  });
  const all = (own) => [...svg.querySelectorAll(own)];
  return { boxes: all('.box.on-way:not(.open-folder), .more-row.on-way'), lines: all('.line.on-way, .line-word.on-way, .request:not(.off-way)') };
}
