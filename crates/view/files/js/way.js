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
function wayBoxes(svg, way, { lines }, world) {
  const boxes = [...svg.querySelectorAll('.box:not(.path-box)')].map((box) => ({ box, part: world.parts.get(box.dataset.part), steps: new Set(), files: [], names: {} })).filter(({ part }) => part);
  const holders = boxes.filter(({ part }) => part.role !== 'data' && part.role !== 'outside').sort((a, b) => pathOf(b.part).length - pathOf(a.part).length);
  const hidden = [];
  // The lines that say the use of the store of the tables.
  const asks = lines.filter(({ word, quiet, to }) => word && !quiet && world.parts.get(to)?.role === 'data' && chooser(world.parts.get(to)));
  for (const { kind, uses, number, names = [] } of way.steps) {
    const tables = kind === 'reads' || kind === 'writes';
    const add = (own, name) => {
      own.steps.add(number);
      if (tables) (own.names[kind] ||= new Set()).add(name);
    };
    for (const { path, name } of uses) {
      const own = holders.find(({ part }) => holdsPath(part, world)(path));
      if (own?.box.matches('.open-folder')) hidden.push({ frame: own, path, number });
      else if (own) {
        if (!own.files.includes(path)) own.files.push(path);
        own.first ||= kind;
        add(own, name);
      }
    }
    for (const own of boxes) {
      const is = own.part.name;
      own.asks ||= asks.some(({ from }) => from === is) && [...way.reached.keys()].some(holdsPath(own.part, world));
      for (const { name } of names) if (tables ? own.asks || asks.some(({ to }) => to === is) : name === is) add(own, name);
    }
  }
  return { on: boxes.filter(({ steps }) => steps.size > 0), hidden };
}

const wayNumbers = (steps) => element('span', 'way-number', [...steps].join(' '));

// The name of a box, then its words: the address, the function, the file or
// the tables.
function paintBox({ box, steps, files, names, first, asks }, way, title) {
  const [icon, line, top, summary, label] = ['.item-head .icon', '.item-line', '.l1', '.summary', '.label'].map((cls) => box.querySelector(cls));
  const room = box.querySelector('foreignObject').width.baseVal.value / 6.7 - 4;
  const [file, ...more] = files.map(fileName);
  const words = first === 'routes' ? [title, label.textContent !== file && file]
    : [first === 'code' ? way.answer.name : !asks && file && `${file}${more.length > 0 ? ` +${more.length}` : ''}`, ...Object.entries(names).map(([kind, own]) => tableWords(kind, [...own], room))].filter(Boolean);
  box.classList.add('on-way');
  if (line) {
    icon?.replaceWith(wayNumbers(steps));
    line.querySelector('.item-text')?.remove();
    // What does not fit is not there: the name of the box stays complete.
    if (file) line.append(element('span', 'item-text', words[0]));
  } else if (top) {
    top.prepend(wayNumbers(steps));
    summary?.remove();
    label.after(element('div', 'summary way-lines', words.map((text) => text && element('div', null, text))));
  }
  sayBox(box, `, step ${[...steps].join(' and ')} of this address${words[0] ? `: ${words.filter(Boolean).join(', ')}` : ''}`);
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

// `title` is the address in the words of its row. The boxes of the way, for
// the camera.
function paintWay(svg, way, title, places, world) {
  const { on, hidden } = wayBoxes(svg, way, places, world);
  svg.classList.add('follows');
  for (const own of on) paintBox(own, way, title);
  paintHidden(svg, hidden);
  for (const box of svg.querySelectorAll('.open-folder')) if (way.steps.some(({ uses }) => uses.some(({ path }) => holdsPath(world.parts.get(box.dataset.part), world)(path)))) box.classList.add('on-way');
  const names = new Set([...svg.querySelectorAll('.box.on-way')].map((box) => box.dataset.part));
  // The routes send the address to its code, or with no code to its page.
  const sends = on.find(({ first }) => first === 'routes')?.part.name;
  const target = way.steps.find(({ kind, uses }) => (kind === 'code' || kind === 'page') && uses.length > 0);
  for (const node of svg.querySelectorAll('.line:not(.quiet-line), .line-word[data-to]')) {
    const { from, to } = node.dataset;
    if (!names.has(from) || !names.has(to) || (from === sends && !(target && holdsPath(world.parts.get(to), world)(target.uses[0].path)))) continue;
    node.classList.add('on-way');
    const [use, ...other] = node.matches('.line-word') ? Object.keys(on.find(({ part }) => part.role === 'data' && part.name === to)?.names || {}) : [];
    if (!use || other.length > 0) continue;
    // A word at the left of its line ends at the same point as before.
    const line = svg.querySelector(`.line[data-from="${CSS.escape(from)}"][data-to="${CSS.escape(to)}"] .path`);
    const { x, width } = node.getBBox();
    node.textContent = use;
    if (x + width <= line.getBBox().x + 2) node.setAttribute('x', x + width - node.getBBox().width);
  }
  return [...svg.querySelectorAll('.box.on-way, .more-row.on-way, .request')];
}
