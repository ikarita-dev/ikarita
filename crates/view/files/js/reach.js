// The addresses to check (33a, "What a change means"): the routes that
// reach a file, from the tool, which follows each route through the code.

// Few enough for the small card.
const REACH_ROWS = 16;

// The routes in the order of their numbers, the files with the numbers of
// their routes, and the changed files of the change view.
function readReach(data, parts) {
  const all = data.now.parts.map((part) => parts.get(part.name));
  const routes = all.flatMap((owner) => owner.entryPoints.filter((item) => item.interface === 'rest').map((item) => ({ owner, item })));
  routes.push(...all.flatMap((owner) => owner.pages.map((item) => ({ owner, item, page: true }))));
  const files = data.reach || [];
  const own = new Map(files);
  // A page that no reader follows has a number and counts nowhere.
  routes.forEach((route, number) => {
    route.number = number;
    const [sure] = route.page ? own.get(route.owner.code.path) || [[]] : [];
    route.left = Boolean(route.page) && !sure.some((first, at) => at % 2 === 0 && first <= number && number <= sure[at + 1]);
  });
  const changed = (data.change ? data.change.parts : []).filter((item) => item.change === 'changed' || item.change === 'new');
  return {
    routes,
    apps: new Map(),
    totals: new Map(),
    files,
    notFollowed: data.notFollowed || [],
    // The place of a folder can be its first file: that file did not change.
    changed: new Set(changed.flatMap((item) => item.files || [parts.get(item.part)].filter((part) => part && pathOf(part) === part.code.path).map(pathOf))),
  };
}

// Each number of a list of runs: the first and the last one of each run.
function eachNumber(runs, act) {
  for (let at = 0; at < runs.length; at += 2) for (let number = runs[at]; number <= runs[at + 1]; number += 1) act(number);
}

const pathsOf = (routes) => new Set(routes.map(({ item }) => item.label.replace(/^\S+ /, '')));

// The routes of the app of a part, as true for each number. Null for the
// app itself, for the way in, which has each route, and with no route.
function appRoutes(part, world) {
  const app = (isCode(part) || part.folder) && nearestApp(part, world.parts);
  if (!app || app === part || hasFact(part, 'urls')) return null;
  const { apps, routes } = world.reach;
  if (!apps.has(app)) {
    const all = new Set(insideParts(app.name, world.parts).concat(app));
    apps.set(app, routes.map(({ owner, left }) => !left && all.has(owner)));
  }
  return apps.get(app).includes(true) ? apps.get(app) : null;
}

// Says for each path if it is of the part.
function holdsPath(part) {
  const folder = `${pathOf(part)}/`;
  return (path) => path === part.code.path || path.startsWith(folder);
}

// The numbers of the routes that reach the files of a part, or of all with
// no part, each with true when the code says it. `changed` takes only the
// changed files.
function routeNumbers(part, world, changed) {
  const found = new Map();
  const holds = part && holdsPath(part);
  for (const [path, runs] of world.reach.files) {
    if ((part && !holds(path)) || (changed && !world.reach.changed.has(path))) continue;
    runs.forEach((list, unsure) => eachNumber(list, (number) => found.set(number, found.get(number) || !unsure)));
  }
  return found;
}

// { sure, unsure, many, words }: `many` when more than half of the routes
// are only approximate; the words then count the other ones (D790).
function checkList(numbers, mine, { routes, totals }) {
  const [sure, unsure] = [true, false].map((own) => [...numbers.keys()].filter((number) => mine[number] && numbers.get(number) === own)
    .sort((a, b) => a - b).map((number) => ({ ...routes[number], sure: own })));
  // One time for each app: each box asks for it.
  if (!totals.has(mine)) totals.set(mine, pathsOf(routes.filter((route, number) => mine[number])).size);
  const many = unsure.length > mine.filter(Boolean).length / 2;
  const { size } = pathsOf(many ? sure : sure.concat(unsure));
  return { sure, unsure, many, words: size > 0 ? `${size} of ${plural(totals.get(mine), 'route')}` : null };
}

// Null for an app whose requests the map does not follow.
const isFollowed = (mine, { files }) => files.some(([, runs]) => runs.some((list) => mine[list[0]]));

// What each address uses, in the words of the card.
function usedWords(part, world, changed) {
  if (!changed) return pathOf(part) === part.code.path ? 'it' : 'a file of this folder';
  const files = [...world.reach.changed].filter(holdsPath(part));
  if (files.length !== 1) return `one of the ${files.length} changed files`;
  return files[0].split('/').pop();
}

// What the list of a class can miss (D788), in the words of the reader: not
// for templates, whose list is complete, and not for the code that answers.
function missingWords(part, world) {
  const app = nearestApp(part, world.parts);
  const { files, notFollowed } = world.reach;
  const own = app && !hasFiles(part) && !answers(part, world) && notFollowed.find(([name]) => name === app.name);
  if (!own || ![[part.code.path], ...files].some(([path]) => path.endsWith(own[1]) && holdsPath(part)(path))) return null;
  return element('p', 'not-in-list', own[2]);
}

// The rows of an app whose folders are its addresses. A long list says one
// time a folder whose addresses all use the file: `/teams/… · 9 routes`; the
// row of the whole app has no path.
function foldAddresses(rows, all) {
  const starts = (path) => path.split('/').slice(1).filter(Boolean).reduce((found, part) => [...found, `${found[found.length - 1]}/${part}`], ['']);
  const count = (list) => {
    const found = new Map();
    for (const { path } of list) for (const start of starts(path)) found.set(start, (found.get(start) || 0) + 1);
    return found;
  };
  const total = count(all);
  if (rows.length < all.length && rows.length <= REACH_ROWS) return rows.sort((a, b) => Boolean(b.sure) - Boolean(a.sure) || codeOrder(a.path, b.path));
  const folded = new Map();
  for (const sure of [true, false]) {
    const own = rows.filter((row) => Boolean(row.sure) === sure);
    const mine = count(own);
    for (const row of own) {
      const start = starts(row.path).find((path) => mine.get(path) > 2 && mine.get(path) === total.get(path));
      const key = start === undefined ? row : `${sure} ${start}`;
      if (!folded.has(key)) folded.set(key, start === undefined ? row : { path: start && `${start}/…`, sure, rows: [] });
      if (start !== undefined) folded.get(key).rows.push(row);
    }
  }
  return [...folded.values()].sort((a, b) => Boolean(b.sure) - Boolean(a.sure) || codeOrder(a.path, b.path));
}

// Each address with what answers it; a folder opens to its addresses.
function addressList(rows, world, quiet) {
  return rows.map((row) => {
    const { path, methods, owner, sure, rows: inside } = row;
    const what = inside ? plural(inside.length, 'route') : owner.pages.some((page) => page.label === path) && !methods ? 'page' : methods.trim() || 'each method';
    const button = actionButton('route', [
      element('span', '', breakable(path || 'Every address', /(?<=[/_])/)),
      element('span', 'route-page', `${what}${!quiet && !sure ? ' · approximate' : ''}`),
    ], () => (inside ? button.replaceWith(...addressList(inside, world, quiet)) : world.go(owner.name)), { title: inside ? 'Show each address' : `Select ${pathOf(owner)}` });
    return button;
  });
}

// The routes by the code that answers them, as on the card of the way in.
function reachSection(part, world) {
  const changed = world.view === 'change';
  if (!changed && world.view !== 'impact') return null;
  const mark = changeOf(part, world);
  if (changed && !(mark && (mark.change === 'changed' || mark.change === 'new' || mark.changedInside))) return null;
  const mine = appRoutes(part, world);
  if (!mine) return null;
  const show = (count, ...content) => section('to-check', 'Addresses to check', count, content);
  const quiet = (text) => element('p', 'none-here', text);
  if (!isFollowed(mine, world.reach)) {
    // Not for a library; the card has the routes of the part itself.
    return changed || nearestApp(part, world.parts).outputs.includes('library') || answers(part, world) ? null
      : show(null, quiet('The map does not know the addresses for this framework yet.'));
  }
  const numbers = routeNumbers(part, world, changed);
  const used = usedWords(part, world, changed);
  const missing = missingWords(part, world);
  if (numbers.size === 0) return show(null, quiet(`The map found no route that uses ${used}.`), missing);
  const { sure, unsure, many, words } = checkList(numbers, mine, world.reach);
  // Where the folder is the address, each address has a file of its own.
  const own = world.reach.routes.some((route) => route.page && mine[route.number]);
  let rows = routeGroups(sure.concat(unsure), world.ways).sort((a, b) => Boolean(b.sure) - Boolean(a.sure));
  if (own) rows = foldAddresses(rows, routeGroups(world.reach.routes.filter((route) => mine[route.number]), world.ways));
  const list = own ? addressList : routeList;
  const mixed = sure.length > 0;
  const first = Math.min(REACH_ROWS, many ? rows.filter((row) => row.sure).length : rows.length);
  const hints = [
    mixed && `${rows[0].path ? 'Each of these routes' : 'Each route of the app'} uses ${used}${unsure.length > 0 && !many ? '; with the word approximate, the code does not say it for sure' : ''}.`,
    many && `Many ${mixed ? 'other ' : ''}routes can use ${used}; the code does not say which.`,
    !mixed && !many && `Approximate: the code does not say that each of these routes uses ${used}.`,
  ];
  return show(words,
    element('p', 'route-hint', hints.filter(Boolean).join(' ')),
    list(rows.slice(0, first), world, !mixed),
    rows.length > first && moreRows(`+${rows.length - first} more`, list(rows.slice(first), world, !mixed)),
    missing);
}

const answers = (part, world) => insideParts(part.name, world.parts).concat(part)
  .some((own) => own.entryPoints.some((item) => item.interface === 'rest') || (own.pages.length > 0 && world.reach.routes.some((route) => route.page && !route.left && route.owner === own)));

// The sign of each changed file and folder in a row of a frame: it has no box.
function markRows(svg, { changed }) {
  for (const row of svg.querySelectorAll('.frame-row')) {
    const { path } = row.dataset;
    const marked = path.endsWith('/') ? [...changed].some((file) => file.startsWith(path)) : changed.has(path);
    if (marked) row.firstChild.replaceWith(element('span', 'row-sign', '~', { title: 'changed' }));
  }
}

// The numbers on the boxes of the path: the changed or the selected part,
// and the code and the pages that its routes go through (33a, D790).
function paintReach(svg, world, chosen) {
  const changed = world.view === 'change';
  if (!changed && !chosen) return;
  let focus = null;
  for (const box of svg.querySelectorAll('.box:not(.path-box, .open-folder, .quiet-box, .dim)')) {
    const part = world.parts.get(box.dataset.part);
    const mine = part && appRoutes(part, world);
    // A row with its own address says more than a number (33g).
    if (!mine || !isFollowed(mine, world.reach) || box.querySelector('.address')) continue;
    const own = changed ? box.matches('.m-changed, .m-new') : part === chosen;
    let numbers = routeNumbers(part, world, changed && own);
    if (!own) {
      if (!box.classList.contains('marked') || !(part.word === 'templates' || answers(part, world))) continue;
      focus ||= routeNumbers(changed ? null : chosen, world, changed);
      numbers = new Map([...numbers].filter(([number]) => focus.has(number)).map(([number, sure]) => [number, sure && focus.get(number)]));
    }
    const { words } = checkList(numbers, mine, world.reach);
    if (words) countBox(box, words);
  }
}
