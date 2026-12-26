// The way of one address (35a): its steps from the data of the tool, and
// the card that says them.

const fileName = (path) => path.split('/').pop();
const holdsNumber = (runs, number) => runs.some((first, at) => at % 2 === 0 && first <= number && number <= runs[at + 1]);
// True for a sure number, false for an approximate one, null for no one.
const sureOf = ([sure, unsure], number) => holdsNumber(sure, number) || (holdsNumber(unsure, number) ? false : null);

// By the number of a route: `routes` the line that has it, `joins` the files
// whose routers it passes before, `code` the function that answers it.
function readWays({ ways = [], wayLimits = [] }) {
  const [routes, code, joins] = [new Map(), new Map(), new Map()];
  const joinsOf = (number) => joins.get(number) || [];
  for (const [path, lines, functions, [wayIn, through]] of ways) {
    eachNumber(wayIn, (number) => joins.set(number, [{ path, line: null, joins: true }, ...joinsOf(number)]));
    eachNumber(through, (number) => joins.set(number, [...joinsOf(number), { path, line: null, joins: true }]));
    for (const [line, runs] of lines) eachNumber(runs, (number) => routes.set(number, { path, line }));
    for (const [name, line, runs] of functions) eachNumber(runs, (number) => code.set(number, { path, name, line }));
  }
  return { ways, routes, joinsOf, code, limits: new Map(wayLimits.map(([app, leftOut, builders]) => [app, { leftOut, builders }])) };
}

// The names of the uses, each with true when one use is sure. First the ones
// of the code that answers, then the ones that the address names, then the
// most used.
function wayNames(uses, answer, address) {
  const names = new Map();
  for (const { path, code, name, sure } of uses) {
    const own = names.get(name) || { name, sure: false, rank: address.includes(name) ? 1e4 : 0 };
    own.sure ||= sure;
    own.rank += path === answer.path && code === answer.name ? 1e6 : 1;
    names.set(name, own);
  }
  return [...names.values()].sort((a, b) => b.rank - a.rank || codeOrder(a.name, b.name));
}

// The steps of an address, in the order of their kinds: the routes, the
// code, the tables, the services, the page. `reached` has each file.
function wayOf(number, { ways: { ways, routes, joinsOf, code, limits }, reach, parts }) {
  const { owner, item } = reach.routes[number];
  const answer = code.get(number) || {};
  const uses = { reads: [], writes: [], open: [], calls: [], shows: [] };
  for (const [path, , functions] of ways) {
    for (const [own, , , items] of functions) {
      for (const [line, kind, name, ...runs] of items) {
        const sure = sureOf(runs, number);
        if (sure !== null) uses[kind].push({ path, code: own, line, name, sure });
      }
    }
  }
  const reached = new Map(reach.files.map(([path, runs]) => [path, sureOf(runs, number)]).filter(([, sure]) => sure !== null));
  // The page of the route, or each page that the code makes.
  const [page] = [...reached.keys()].filter((path) => path.endsWith(`/${item.page}`)).sort((a, b) => reached.get(b) - reached.get(a) || a.length - b.length);
  const shown = page ? [{ path: page, sure: true }] : uses.shows.map(({ name, sure }) => ({ path: name, sure }));
  delete uses.shows;
  const pages = shown.map((own) => ({ ...own, line: null, name: item.page || pageName(own.path) }));
  // No table does not say that the address uses none.
  const { leftOut = [], builders = [] } = limits.get(nearestApp(owner, parts).name) || {};
  const isHidden = builders.length > 0 && ['reads', 'writes', 'open'].every((kind) => uses[kind].length === 0);
  const steps = [
    { kind: 'routes', uses: [...joinsOf(number), routes.get(number)] },
    { kind: 'code', uses: answer.path ? [answer] : [] },
    ...Object.entries(uses).filter(([, own]) => own.length > 0).map(([kind, own]) => ({ kind, uses: own, names: wayNames(own, answer, item.label) })),
    isHidden && { kind: 'none', uses: [] },
    { kind: 'page', uses: pages, names: item.page && !page ? [{ name: item.page, sure: true }] : wayNames(pages, answer, item.label) },
  ].filter(Boolean).map((step, at) => ({ ...step, number: at + 1 }));
  return { owner, answer, steps, reached, leftOut, builders };
}

// `a, b and c`, each name strong.
const strongNames = (names) => names.map((name, at) => [at === 0 ? '' : at === names.length - 1 ? ' and ' : ', ', element('b', null, breakable(name))]);
// The name of a page as the code writes it: without the folder of all pages.
const pageName = (path) => path.replace(/^.*?\b(templates|views)\//, '');
const useName = (step, name, world) => (step.kind === 'calls' ? world.parts.get(name).label : name);

// More names than this in one sentence are hard to read.
const MANY = 6;

// The tables of a step by folder: of the folders whose code uses a table,
// the one with the fewest tables is its home. The tables that the address
// writes are first.
function tableList(names, { uses }, steps) {
  const written = new Set(steps.find(({ kind }) => kind === 'writes')?.names.map(({ name }) => name));
  const tables = new Map();
  for (const { path, name } of uses) {
    const folder = path.slice(0, path.lastIndexOf('/') + 1) || './';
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

// The sentences of a step; a name that the code does not say for sure is
// in its own one.
function stepWords(step, { answer, builders, steps }, world) {
  const { kind, uses, names } = step;
  if (kind === 'routes') {
    const files = uses.map(({ path }) => fileName(path));
    const joins = files.length > 4 ? [strongNames(files.slice(0, 1)), ` and ${plural(files.length - 2, 'more file')} join it, `]
      : files.length > 1 && [strongNames(files.slice(0, -1)), files.length > 2 ? ' join it, ' : ' joins it, '];
    return [joins, strongNames(files.slice(-1)), ' sends it to the code.'];
  }
  if (kind === 'code') return answer.name ? [strongNames([answer.name]), ' answers it.'] : 'The map cannot name the code that answers it.';
  const library = builders.length > 0 && ` This app asks its database with ${builders.join(' and ')}: the map reads only the text of SQL.`;
  const hasTables = steps.some((own) => own.kind === 'reads' || own.kind === 'writes');
  if (kind === 'none') return ['The map finds no table. Perhaps it uses some.', library];
  if (kind === 'open') return [`The map cannot name the table of ${plural(uses.length, 'query', 'queries')}. Perhaps it uses ${hasTables ? 'more tables' : 'some'}.`, library];
  if (kind === 'page' && names.length === 0) return 'The map finds no page. It can answer with data, or go to another address.';
  const word = { reads: 'read', writes: 'write', calls: 'call', page: 'show' }[kind];
  const [sure, unsure] = [true, false].map((own) => names.filter((name) => name.sure === own).map(({ name }) => useName(step, name, world)));
  // One function that is not the one that answers.
  const [{ path, code } = {}] = uses;
  const other = kind !== 'page' && uses.every((use) => use.path === path && use.code === code) && (path !== answer.path || code !== answer.name);
  const said = (all, end) => ((kind === 'reads' || kind === 'writes') && all.length > MANY ? [plural(all.length, 'table'), '.', tableList(all, step, steps)] : [strongNames(all), end, '.']);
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
function stepPlaces(step, world) {
  const places = new Map();
  for (const { path, line, name } of step.uses) {
    const text = line === null ? path : `${path}:${line}`;
    if (!places.has(text)) places.set(text, { path, line, names: [] });
    if (line !== null && step.names?.length > 1) places.get(text).names.push(useName(step, name, world));
  }
  const said = new Set();
  const isNew = new Set([...places.values()].filter(({ names }) => names.filter((name) => !said.has(name) && said.add(name)).length > 0));
  const rows = [...places].sort(([, a], [, b]) => isNew.has(b) - isNew.has(a)).map(([text, place]) => element('div', 'way-place', [
    placeLink(world, place, text),
    element('span', 'way-names', ` ${place.names.join(', ')}`),
  ]));
  return firstRows(rows, 3, 'more place');
}

// The folders of the other files, the ones with the most files first. A
// folder opens to its files.
function passedSection({ steps, reached }, world) {
  const named = new Set(steps.flatMap(({ uses }) => uses.map(({ path }) => path)));
  const folders = new Map();
  for (const path of reached.keys()) {
    const folder = path.slice(0, path.lastIndexOf('/') + 1) || './';
    if (!named.has(path)) folders.set(folder, [...(folders.get(folder) || []), path]);
  }
  const all = [...folders].sort((a, b) => b[1].length - a[1].length || codeOrder(a[0], b[0]));
  const rows = all.map(([folder, files]) => moreRows([breakable(folder), element('span', 'way-names', ` ${plural(files.length, 'file')}`)],
    files.map((path) => element('div', 'way-place', placeLink(world, { path, line: null }, path)))));
  return rows.length > 0 && section('passes', 'Other files that it passes', all.reduce((sum, [, files]) => sum + files.length, 0), firstRows(rows, 5, 'more folder'));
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
    section('way', 'The way of this address', null, element('ol', 'way-steps', way.steps.map((step) => element('li', 'way-step', [
      element('span', 'way-number', step.number, { 'aria-hidden': 'true' }),
      element('div', null, [element('div', 'way-words', stepWords(step, way, world)), stepPlaces(step, world)]),
    ])))),
    passedSection(way, world),
    notKnown('What the map does not follow', way.leftOut),
  ];
}
