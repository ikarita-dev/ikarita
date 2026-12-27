// The way of one address (35a): its steps from the data of the tool, and
// the card that says them.

const fileName = (path) => path.split('/').pop();
const holdsNumber = (runs, number) => runs.some((first, at) => at % 2 === 0 && first <= number && number <= runs[at + 1]);
// True for a sure number, false for an approximate one, null for no one.
const sureOf = ([sure, unsure], number) => holdsNumber(sure, number) || (holdsNumber(unsure, number) ? false : null);

// By the number of a route: `routes` the line that has it, `joins` the files
// whose routers it passes before, `code` the function that answers it.
function readWays({ ways = [], wayLimits = [], wayStarts = [], wayPieces = [] }) {
  const [routes, code, joins] = [new Map(), new Map(), new Map()];
  const joinsOf = (number) => joins.get(number) || [];
  for (const [path, lines, functions, [wayIn, through]] of ways) {
    eachNumber(wayIn, (number) => joins.set(number, [{ path, line: null, joins: true }, ...joinsOf(number)]));
    eachNumber(through, (number) => joins.set(number, [...joinsOf(number), { path, line: null, joins: true }]));
    for (const [line, runs] of lines) eachNumber(runs, (number) => routes.set(number, { path, line }));
    for (const [name, line, runs] of functions) eachNumber(runs, (number) => code.set(number, { path, name, line }));
  }
  return { ways, routes, joinsOf, code, starts: new Map(wayStarts), pieces: wayPieces, limits: new Map(wayLimits.map(([app, leftOut, builders]) => [app, { leftOut, builders }])) };
}

// The names of the uses, each with true when one use is sure. First the ones
// of the code that answers, then the ones that the address names, then the
// most used.
function wayNames(uses, answer, address) {
  const names = new Map();
  for (const { path, code, name, sure, near } of uses) {
    const own = names.get(name) || { name, sure: false, rank: address.includes(name) ? 1e4 : 0 };
    own.sure ||= sure;
    own.near ||= near;
    own.rank += path === answer.path && code === answer.name ? 1e6 : 1;
    names.set(name, own);
  }
  return [...names.values()].sort((a, b) => b.rank - a.rank || codeOrder(a.name, b.name));
}

// What the code of an address or of a piece does, by kind. `isSure` is false
// when the code does not say that it runs.
function usesOf(number, ways, isSure, told) {
  const uses = { reads: [], writes: [], open: [], calls: [], through: [], gap: [], shows: [], asks: [], once: [], package: [] };
  for (const [path, , functions] of ways) {
    for (const [code, , , items] of functions) {
      for (const [line, kind, name, sure, unsure, near = []] of items) {
        const own = sureOf([sure, unsure], number);
        if (own !== null) uses[kind].push({ path, code, line, name, sure: own && isSure, near: holdsNumber(near, number) });
      }
    }
  }
  // A gap of the whole way is only at its first step.
  const { shows, asks, once, package: packages, ...own } = uses;
  own.gap.push(...once.filter(({ name }) => !told.has(name)));
  for (const { name } of once) told.add(name);
  return { shows, asks, packages, own };
}

// `reads` and `writes` with the same tables are one sentence (35c).
const saysNames = ({ names }) => names.map(({ name, sure }) => `${name} ${sure}`).sort().join();
const isBoth = (step, at, all) => ({ ...step, isBoth: ['reads', 'writes'].every((kind) => all.some((own) => own.kind === kind && saysNames(own) === saysNames(step))) });

// The steps of an address, in the order of their kinds: the routes, the
// code, the tables, the services, the page. Then one step for each address,
// action and function that this code asks, with all that it does (35c).
// `reached` has each file.
function wayOf(number, { ways: { ways, routes, joinsOf, code, limits, starts, pieces }, reach, parts }) {
  const { owner, item, page: isPage } = reach.routes[number];
  const app = nearestApp(owner, parts).name;
  const start = starts.get(app);
  const answer = code.get(number) || {};
  const told = new Set();
  const { own: uses, shows, asks, packages } = usesOf(number, ways, true, told);
  const items = (all, from) => Object.entries(all).filter(([, own]) => own.length > 0).map(([kind, own]) => ({ kind, uses: own, answer: from, names: wayNames(own, from, item.label) })).map(start ? isBoth : (own) => own);
  const reached = new Map(reach.files.map(([path, runs]) => [path, sureOf(runs, number)]).filter(([, sure]) => sure !== null));
  // The page of the route, or each page that the code makes.
  const [page] = [...reached.keys()].filter((path) => path.endsWith(`/${item.page}`)).sort((a, b) => reached.get(b) - reached.get(a) || a.length - b.length);
  const shown = page ? [{ path: page, sure: true }] : shows.map(({ name, sure }) => ({ path: name, sure }));
  const pages = shown.map((own) => ({ ...own, line: null, name: item.page || pageName(own.path) }));
  const { leftOut = [], builders = [] } = limits.get(app) || {};
  const asked = [];
  const seen = new Set([number]);
  const follow = (all) => {
    for (const { name, sure, path, line } of [...all].sort((a, b) => b.sure - a.sure)) {
      const to = Number(name);
      if (seen.has(to)) continue;
      seen.add(to);
      const route = reach.routes[to];
      const from = code.get(to) || {};
      const next = usesOf(to, ways, sure, told);
      packages.push(...next.packages);
      const head = { kind: 'asks', to: from.path || routes.get(to)?.path, uses: [route ? { path, line } : from], names: [{ name: route ? route.item.label : from.name, sure }], library: pieces[to - reach.routes.length], route };
      asked.push([head, ...items(next.own, from)]);
      follow(next.asks);
    }
  };
  follow(asks);
  // No table does not say that the address uses none.
  const isHidden = (builders.length > 0 || start) && ![...items(uses, answer), ...asked.flat()].some(({ kind }) => ['reads', 'writes', 'open', 'gap'].includes(kind));
  const none = isHidden && [{ kind: 'none', uses: [] }];
  const steps = [
    ...(start && isPage ? [[{ kind: 'start', text: start, uses: [routes.get(number)] }]] : [
      [{ kind: 'routes', uses: [...joinsOf(number), routes.get(number)] }],
      [{ kind: 'code', uses: answer.path ? [answer] : [] }],
    ]),
    ...items(uses, answer).map((step) => [step]),
    !start && none,
    ...asked,
    start && none,
    !start && [{ kind: 'page', uses: pages, answer, names: item.page && !page ? [{ name: item.page, sure: true }] : wayNames(pages, answer, item.label) }],
  ].filter(Boolean).map((own, at) => ({ items: own, number: at + 1 }));
  return { owner, answer, steps, items: steps.flatMap(({ items: all, number: own }) => all.map((step) => ({ ...step, number: own }))), reached, leftOut, builders, packages: wayNames(packages, answer, '') };
}

// `a, b and c`, each name strong.
const strongNames = (names) => names.map((name, at) => [at === 0 ? '' : at === names.length - 1 ? ' and ' : ', ', element('b', null, breakable(name))]);
// The name of a page as the code writes it: without the folder of all pages.
const pageName = (path) => path.replace(/^.*?\b(templates|views)\//, '');
const useName = (step, name, world) => (step.kind === 'calls' ? world.parts.get(name).label : name);

const folderOf = (path) => path.slice(0, path.lastIndexOf('/') + 1) || './';

// More names than this in one sentence are hard to read.
const MANY = 6;

// The tables of a step by folder: of the folders whose code uses a table,
// the one with the fewest tables is its home. The tables that the address
// writes are first.
function tableList(names, { uses }, items) {
  const written = new Set(items.find(({ kind }) => kind === 'writes')?.names.map(({ name }) => name));
  const tables = new Map();
  for (const { path, name } of uses) {
    const folder = folderOf(path);
    if (!tables.has(folder)) tables.set(folder, new Set());
    tables.get(folder).add(name);
  }
  const homes = [...tables].sort((a, b) => a[1].size - b[1].size || codeOrder(a[0], b[0]));
  const folders = new Map();
  const rank = (name) => (written.has(name) ? 0 : 1);
  for (const name of [...names].sort((a, b) => rank(a) - rank(b))) {
    const [folder] = homes.find(([, own]) => own.has(name));
    folders.set(folder, [...(folders.get(folder) || []), name]);
  }
  // The last name of a folder, when no other one has it.
  const last = (folder) => folder.split('/').slice(-2).join('/');
  const isAlone = (folder) => [...folders.keys()].filter((other) => last(other) === last(folder)).length === 1;
  return element('ul', 'way-tables', [...folders].map(([folder, own]) => element('li', null, [
    element('span', 'way-names', [breakable(isAlone(folder) ? last(folder) : folder), ': '], { title: folder }), strongNames(own),
  ])));
}

// The nearest tables of a long list, then the other ones (35c).
function nearTables(all, step, items) {
  const isNear = (own) => step.names.some(({ name, near }) => near && name === own);
  const [near, far] = [true, false].map((own) => all.filter((name) => isNear(name) === own));
  return near.length > 0 && far.length > 0
    ? [tableList(near, step, items), moreRows(`+${plural(far.length, 'more table')}`, tableList(far, step, items))]
    : tableList(all, step, items);
}

// The functions before a service, in the order of the way: `2 sendEmail`.
function betweenOf({ answer }, items) {
  const [{ names } = { names: [] }] = items.filter((own) => own.kind === 'through' && own.answer === answer);
  const all = names.map(({ name }) => name.split(' ')).sort((a, b) => a[0] - b[0]).map(([, name]) => name);
  return [...new Set(all)].filter((name) => name !== answer.name && !name.includes('.'));
}

// The sentences of a step; a name that the code does not say for sure is
// in its own one.
function stepWords(step, { answer: first, builders, items }, world) {
  const { kind, uses, names, answer = first } = step;
  if (kind === 'start') {
    const [before, after] = step.text.split('{}');
    return [before, strongNames([fileName(uses[0].path)]), after];
  }
  if (kind === 'asks') {
    const [{ name, sure }] = names;
    const [can, end] = step.library ? step.library.split(/ ?\{\}/) : step.route ? ['it can ask', '.'] : ['it can run', ' on the server.'];
    const words = [sure ? can.replace('it', 'It') : `Perhaps ${can}`, ' ', strongNames([name]), end];
    return sure ? words : element('div', 'perhaps', words);
  }
  if (kind === 'through' || (kind === 'writes' && step.isBoth)) return null;
  if (kind === 'gap') {
    const lines = (all) => all.map(({ name }) => element('div', null, breakable(name)));
    return [lines(names.slice(0, 3)), names.length > 3 && moreRows(`+${plural(names.length - 3, 'more gap')}`, lines(names.slice(3)))];
  }
  if (kind === 'routes') {
    const files = uses.map(({ path }) => fileName(path));
    const joins = files.length > 4 ? [strongNames(files.slice(0, 1)), ` and ${plural(files.length - 2, 'more file')} join it, `]
      : files.length > 1 && [strongNames(files.slice(0, -1)), files.length > 2 ? ' join it, ' : ' joins it, '];
    return [joins, strongNames(files.slice(-1)), ' sends it to the code.'];
  }
  if (kind === 'code') return answer.name ? [strongNames([answer.name]), ' answers it.'] : 'The map cannot name the code that answers it.';
  const library = builders.length > 0 && ` This app asks its database with ${builders.join(' and ')}: the map reads only the text of SQL.`;
  const hasTables = items.some((own) => own.kind === 'reads' || own.kind === 'writes');
  if (kind === 'none') return ['The map finds no table. Perhaps it uses some.', library];
  if (kind === 'open') return [`The map cannot name the table of ${plural(uses.length, 'query', 'queries')}. Perhaps it uses ${hasTables ? 'more tables' : 'some'}.`, library];
  if (kind === 'page' && names.length === 0) return 'The map finds no page. It can answer with data, or go to another address.';
  const word = { reads: step.isBoth ? 'read and write' : 'read', writes: 'write', calls: 'call', page: 'show' }[kind];
  const [sure, unsure] = [true, false].map((own) => names.filter((name) => name.sure === own).map(({ name }) => useName(step, name, world)));
  // One function that is not the one that answers.
  const [{ path, code } = {}] = uses;
  const other = kind !== 'page' && uses.every((use) => use.path === path && use.code === code) && (path !== answer.path || code !== answer.name);
  // The functions between, when they are few enough to help.
  const between = kind === 'calls' ? betweenOf(step, items) : [];
  const by = between.length > 0 && between.length < 4 && [', through ', strongNames(between)];
  const said = (all, end) => ((kind === 'reads' || kind === 'writes') && all.length > MANY ? [plural(all.length, 'table'), '.', nearTables(all, step, items)] : [strongNames(all), by || end, '.']);
  return [
    sure.length > 0 && [`It can ${word} `, said(sure, other && `, in ${code}`)],
    unsure.length > 0 && element('div', 'perhaps', [`Perhaps it can ${sure.length > 0 ? 'also ' : ''}${word} `, said(unsure)]),
  ];
}

const firstRows = (rows, first, one) => [rows.slice(0, first), rows.length > first && moreRows(`+${plural(rows.length - first, one)}`, rows.slice(first))];

// A place that opens its file: over the map on the local page, at its line.
const placeLink = (world, place, text) => (world.read ? actionButton('place link', breakable(text), () => world.read(place.path, place.line)) : placeNode(world.links, place));

// The places of a step, first one for each name. With more than one name in
// the step, each place has its own.
function stepPlaces({ items }, world) {
  const places = new Map();
  const isOne = items.length === 1 && !(items[0].names?.length > 1);
  for (const step of items) {
    for (const { path, line, name } of step.uses) {
      const text = line === null ? path : `${path}:${line}`;
      if (!places.has(text)) places.set(text, { path, line, names: [] });
      if (line !== null && !isOne && ['reads', 'writes', 'calls'].includes(step.kind)) places.get(text).names.push(useName(step, name, world));
    }
  }
  const [first] = places.values();
  const said = new Set();
  const isNew = new Set([...places.values()].filter(({ names }) => names.filter((name) => !said.has(name) && said.add(name)).length > 0));
  const rows = [...places].sort(([, a], [, b]) => (b === first) - (a === first) || isNew.has(b) - isNew.has(a)).map(([text, place]) => element('div', 'way-place', [
    placeLink(world, place, text),
    element('span', 'way-names', ` ${[...new Set(place.names)].join(', ')}`),
  ]));
  return firstRows(rows, 3, 'more place');
}

// The folders of the other files, the ones with the most files first. A
// folder opens to its files.
function passedSection({ items, reached }, world) {
  const named = new Set(items.flatMap(({ uses }) => uses.map(({ path }) => path)));
  const folders = new Map();
  for (const path of reached.keys()) {
    const folder = folderOf(path);
    if (!named.has(path)) folders.set(folder, [...(folders.get(folder) || []), path]);
  }
  const all = [...folders].sort((a, b) => b[1].length - a[1].length || codeOrder(a[0], b[0]));
  const rows = all.map(([folder, files]) => moreRows([breakable(folder), element('span', 'way-names', ` ${plural(files.length, 'file')}`)],
    files.map((path) => element('div', 'way-place', placeLink(world, { path, line: null }, path)))));
  return rows.length > 0 && section('passes', 'Other files that it passes', all.reduce((sum, [, files]) => sum + files.length, 0), firstRows(rows, 5, 'more folder'));
}

// The packages whose work the way does not show, one time for the address.
const FIRST_PACKAGES = 5;
function packagesLine({ packages }) {
  const said = (own, start) => {
    const names = packages.filter(({ sure }) => sure === own).map(({ name }) => name);
    return names.length > 0 && element('div', null, [`${start} uses packages that this way does not follow: `, strongNames(names.slice(0, FIRST_PACKAGES)), names.length > FIRST_PACKAGES ? '' : '.',
      names.length > FIRST_PACKAGES && moreRows(`+${plural(names.length - FIRST_PACKAGES, 'more package')}`, element('div', null, strongNames(names.slice(FIRST_PACKAGES))))]);
  };
  return packages.length > 0 && element('div', 'way-packages', [said(true, 'It also'), said(false, 'Perhaps it also')]);
}

// The card of an address.
function wayCard(way, title, world) {
  return [
    element('div', 'card-head', [
      element('h2', 'card-label', breakable(title)),
      element('div', 'card-kind', element('span', 'kind', `address of ${nearestApp(way.owner, world.parts).label}`)),
      element('div', 'card-buttons', cardButton('Close', false, () => world.close())),
    ]),
    title.includes('…') && element('p', 'none-here', 'The map does not know the part of this address that it shows as “…”.'),
    section('way', 'The way of this address', null, [element('ol', 'way-steps', way.steps.map((step) => element('li', 'way-step', [
      element('span', 'way-number', step.number, { 'aria-hidden': 'true' }),
      element('div', null, [step.items.map((own) => stepWords(own, way, world)).filter(Boolean).map((words) => element('div', 'way-words', words)), stepPlaces(step, world)]),
    ]))), packagesLine(way)]),
    passedSection(way, world),
    notKnown('What the map does not follow', way.leftOut),
  ];
}
