// The addresses to check (33a, "What a change means"): the routes that
// reach a file, from the tool, which follows each route through the code.

// The addresses of a list, few enough for the small card.
const REACH_ROWS = 16;

// The routes in the order of their numbers, the files with the numbers of
// their routes, and the changed files of the change view. `signs` has also
// the ones that no route reaches; the list "Parts" knows them all.
function readReach(data, parts, { paths, nodes }) {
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
  const signs = new Set([...paths].filter(([, key]) => !nodes.get(key).folder && nodes.get(key).sign).map(([path]) => path));
  return {
    routes, files, signs,
    // The apps whose routes "can" reach a file (33c, D835).
    can: new Set(data.canReach || []),
    numbers: new Map(routes.map(({ item, number }) => [item, number])),
    apps: new Map(),
    totals: new Map(),
    notFollowed: data.notFollowed || [],
    // The place of a part is no source: it can be a file that did not change.
    changed: new Set([
      ...changed.flatMap((item) => item.files || []),
      ...files.map(([path]) => path).filter((path) => signs.has(path)),
    ]),
  };
}

// Each number of a list of runs: the first and the last one of each run.
function eachNumber(runs, act) {
  for (let at = 0; at < runs.length; at += 2) for (let number = runs[at]; number <= runs[at + 1]; number += 1) act(number);
}

const pathOfRoute = ({ item }) => item.label.replace(/^\S+ /, '');
const pathsOf = (routes) => new Set(routes.map(pathOfRoute));

// The routes of the app of a part, as true for each number: for a library,
// the ones of the apps that reach its code (33c). Null for an app with
// routes, for the way in, which has each route, and with no route.
function appRoutes(part, world) {
  // Two apps can have one root folder: the routes say whose folder it is.
  const [first] = part.quiet ? routeNumbers(part, world).keys() : [];
  const app = (isCode(part) || part.folder || part.quiet) && nearestApp(first === undefined ? part : world.reach.routes[first].owner, world.parts);
  if (!app || hasFact(part, 'urls')) return null;
  const { apps, routes, can } = world.reach;
  if (!apps.has(app)) {
    const all = new Set(insideParts(app.name, world.parts).concat(app));
    let mine = routes.map(({ owner, left }) => !left && all.has(owner));
    const isLibrary = can.size > 0 && !mine.includes(true);
    if (isLibrary) {
      const users = new Set([...routeNumbers(app, world).keys()].map((number) => nearestApp(routes[number].owner, world.parts)));
      mine = routes.map(({ owner, left }) => !left && users.has(nearestApp(owner, world.parts)));
    }
    apps.set(app, { mine, isLibrary });
  }
  const { mine, isLibrary } = apps.get(app);
  return mine.includes(true) && (app !== part || isLibrary) ? mine : null;
}

// The files of the parts of a part, for the one that is no folder.
const codeOf = (part, world) => new Set([part, ...insideParts(part.name, world.parts)].map(({ code }) => code.path));

// Says for each path if it is of the part.
function holdsPath(part, world) {
  const folder = `${pathOf(part)}/`;
  const files = codeOf(part, world);
  return (path) => files.has(path) || path.startsWith(folder);
}

// The numbers of the routes that reach the files of a part, or of all with
// no part, each with true when the code says it. `changed` takes only the
// changed files.
function routeNumbers(part, world, changed, holds = part && holdsPath(part, world)) {
  const found = new Map();
  for (const [path, runs] of world.reach.files) {
    if ((holds && !holds(path)) || (changed && !world.reach.changed.has(path))) continue;
    runs.forEach((list, unsure) => eachNumber(list, (number) => found.set(number, found.get(number) || !unsure)));
  }
  return found;
}

// The exact routes, the paths of only the other ones, and the words of the
// number: it counts the exact paths, and the other ones when there is no
// exact one (D956).
function checkList(numbers, mine, { routes, totals }) {
  const [sure, others] = [true, false].map((own) => [...numbers.keys()].filter((number) => mine[number] && numbers.get(number) === own)
    .sort((a, b) => a - b).map((number) => routes[number]));
  // One time for each app: each box asks for it.
  if (!totals.has(mine)) totals.set(mine, pathsOf(routes.filter((route, number) => mine[number])).size);
  const paths = pathsOf(sure);
  const unsure = others.filter((route) => !paths.has(pathOfRoute(route)));
  return { sure, unsure, words: paths.size > 0 ? `${paths.size} of ${plural(totals.get(mine), 'route')}` : approximate(pathsOf(unsure).size) || null };
}

const approximate = (size) => size > 0 && `${size} approximate`;

// Null for an app whose requests the map does not follow.
const isFollowed = (mine, { files }) => files.some(([, runs]) => runs.some((list) => mine[list[0]]));

const NO_ADDRESSES = 'The map does not know the addresses for this framework yet.';

// True when a route of the list "can" reach the file.
const isCan = (mine, { can, routes }, { parts }) => can.size > 0 && routes.some(({ owner }, number) => mine[number] && can.has(nearestApp(owner, parts).name));

// What each address uses, in the words of the card.
function usedWords(part, world, changed, can) {
  if (!changed) {
    if (!can) return pathOf(part) === part.code.path ? 'it' : 'a file of this folder';
    return part.quiet || codeOf(part, world).size > 1 || hasFiles(part) ? `a file of this ${part.word}` : 'this file';
  }
  const files = [...world.reach.changed].filter(holdsPath(part, world));
  if (files.length !== 1) return `one of the ${files.length} changed files`;
  // Many files of an app with no fixed names are `mod.rs`.
  return files[0].split('/').slice(can ? -2 : -1).join('/');
}

// How many routes reach a file or a folder of the list with no part, for
// its row on the card of its folder.
function routeCount(node, world) {
  const path = node.title.split(' · ')[0];
  const numbers = routeNumbers(null, world, false, (file) => (node.folder ? file.startsWith(path) : file === path));
  const [exact, all] = [true, false].map((only) => pathsOf([...numbers.keys()].filter((number) => !only || numbers.get(number)).map((number) => world.reach.routes[number])).size);
  return exact > 0 ? plural(exact, 'route', 'routes') : approximate(all);
}

// What the list of a class can miss (D788), in the words of the reader: not
// for templates, whose list is complete, and not for the code that answers.
function missingWords(part, world) {
  const app = nearestApp(part, world.parts);
  const { files, notFollowed } = world.reach;
  const own = app && !hasFiles(part) && !answers(part, world) && notFollowed.find(([name]) => name === app.name);
  const holds = own && holdsPath(part, world);
  if (!own || ![[part.code.path], ...files].some(([path]) => path.endsWith(own[1]) && holds(path))) return null;
  return element('p', 'not-in-list', own[2]);
}

const byAddress = (a, b) => codeOrder(a.path, b.path);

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
  if (rows.length < all.length && rows.length <= REACH_ROWS) return rows.sort(byAddress);
  const folded = new Map();
  const mine = count(rows);
  for (const row of rows) {
    const start = starts(row.path).find((path) => mine.get(path) > 2 && mine.get(path) === total.get(path));
    const key = start === undefined ? row : start;
    if (!folded.has(key)) folded.set(key, start === undefined ? row : { path: start && `${start}/…`, rows: [] });
    if (start !== undefined) folded.get(key).rows.push(row);
  }
  return [...folded.values()].sort(byAddress);
}

// How many addresses the rows have: GET and POST can be two rows of one.
const pathsIn = (rows) => new Set(rows.flatMap((row) => row.rows || row).map((row) => row.path)).size;

// Each address with what answers it; a folder opens to its addresses.
function addressList(rows, world) {
  return rows.map((row) => {
    const { path, methods, owner, number, rows: inside } = row;
    const what = inside ? plural(pathsIn(inside), 'route') : owner.pages.some((page) => page.label === path) && !methods ? 'page' : methods.trim() || 'each method';
    const button = actionButton('route', [
      element('span', '', breakable(path || 'Every address', /(?<=[/_])/)),
      element('span', 'route-page', what),
    ], (event) => (inside ? button.replaceWith(...addressList(inside, world)) : number === null ? world.go(owner.name) : world.follow(number, event.detail === 0)),
    { title: inside ? 'Show each address' : number === null ? `Select ${pathOf(owner)}` : 'Follow this address' });
    return button;
  });
}

// The routes by the code that answers them, as on the card of the way in.
function reachSection(part, world) {
  const changed = world.view === 'change';
  if (!changed && world.view !== 'impact') return null;
  const mark = changeOf(part, world);
  if (changed && !(mark ? mark.change === 'changed' || mark.change === 'new' || mark.changedInside
    : part.quiet && [...world.reach.changed].some(holdsPath(part, world)))) return null;
  const mine = appRoutes(part, world);
  if (!mine) return null;
  const show = (count, ...content) => section('to-check', 'Addresses to check', count, content);
  const quiet = (text) => element('p', 'none-here', text);
  if (!isFollowed(mine, world.reach)) {
    // Not for a library; the card has the routes of the part itself.
    return changed || nearestApp(part, world.parts).outputs.includes('library') || answers(part, world) ? null
      : show(null, quiet(NO_ADDRESSES));
  }
  const numbers = routeNumbers(part, world, changed);
  const can = isCan(mine, world.reach, world);
  const used = usedWords(part, world, changed, can);
  const missing = missingWords(part, world);
  if (numbers.size === 0) return show(null, quiet(`The map found no route that ${can ? 'can use' : 'uses'} ${used}.`), missing);
  return show(...checkRows(numbers, mine, used, can, world), missing);
}

// The number of the addresses, the words and the rows of the list. Each
// number counts paths: a path with two rows (GET and POST run other code) is
// one address, and its rows are together (33a). The approximate ones are in
// one closed row at the end, open when there is no exact one (D956).
function checkRows(numbers, mine, used, can, world, most = REACH_ROWS) {
  const { sure, unsure, words } = checkList(numbers, mine, world.reach);
  // Where the folder is the address, each address has a file of its own.
  const own = world.reach.routes.some((route) => route.page && mine[route.number]);
  const [exact, others] = [sure, unsure].map((routes) => routeGroups(routes, world.ways));
  const rows = own ? foldAddresses(exact, routeGroups(world.reach.routes.filter((route) => mine[route.number]), world.ways)) : exact;
  const list = own ? addressList : (found) => routeList(found, world, !can);
  // The first rows, then the other ones behind a row.
  const paged = (all) => {
    const shown = new Set([...new Set(all.map((row) => row.path))].slice(0, most));
    const [first, rest] = [true, false].map((is) => all.filter((row) => shown.has(row.path) === is));
    return [list(first, world), rest.length > 0 && moreRows(`+${pathsIn(rest)} more`, list(rest, world))];
  };
  const more = others.length > 0 && moreRows(`${rows.length > 0 ? '+' : ''}${approximate(pathsIn(others))}: the code does not say it for sure`, paged(others));
  if (more && rows.length === 0) more.open = true;
  const hints = [
    rows.length > 0 ? `${rows[0].path ? 'Each of these routes' : 'Each route of the app'} ${can ? 'can use' : 'uses'} ${used}.`
      : `The map found no route that ${can ? 'can use' : 'uses'} ${used} for sure.`,
    can && '"Can" means: the code of the route can reach it. A request does not always do it.',
  ];
  return [words, [element('p', 'route-hint', hints.filter(Boolean).join(' ')), paged(rows), more]];
}

// The addresses that use a file of `world.reach.changed`, in each app that has
// one: the routes of another app do not count. Null for none.
function checkSection(world, most) {
  const { changed, files, routes } = world.reach;
  const numbers = routeNumbers(null, world, true);
  if (numbers.size === 0) return null;
  const appOf = ({ owner }) => nearestApp(owner, world.parts);
  const apps = new Set([...numbers.keys()].map((number) => appOf(routes[number])));
  const mine = routes.map((route) => !route.left && apps.has(appOf(route)));
  const used = files.filter(([path]) => changed.has(path));
  const words = used.length === 1 ? used[0][0].split('/').slice(-2).join('/') : `one of the ${used.length} changed files`;
  return section('to-check', 'Addresses to check', ...checkRows(numbers, mine, words, isCan(mine, world.reach, world), world, most));
}

const answers = (part, world) => insideParts(part.name, world.parts).concat(part)
  .some((own) => own.entryPoints.some((item) => item.interface === 'rest') || (own.pages.length > 0 && world.reach.routes.some((route) => route.page && !route.left && route.owner === own)));

// The sign of each changed file and folder in a row of a frame: it has no
// box. `changed` has also the files of the map that the list hides.
function markRows(svg, { changed, signs }) {
  for (const row of svg.querySelectorAll('.frame-row')) {
    const { path } = row.dataset;
    const marked = path.endsWith('/') ? [...changed, ...signs].some((file) => file.startsWith(path)) : changed.has(path) || signs.has(path);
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
