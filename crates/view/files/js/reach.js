// The addresses to check (33a, "What a change means"): the routes that
// reach a file, from the tool, which follows each route through the code.

// Few enough for the small card.
const REACH_ROWS = 16;

// The routes in the order of their numbers, the files with the numbers of
// their routes, and the changed files of the change view.
function readReach(data, parts) {
  const all = data.now.parts.map((part) => parts.get(part.name));
  const routes = all.flatMap((owner) => owner.entryPoints.filter((item) => item.interface === 'rest').map((item) => ({ owner, item })));
  const changed = (data.change ? data.change.parts : []).filter((item) => item.change === 'changed' || item.change === 'new');
  return {
    routes,
    apps: new Map(),
    totals: new Map(),
    files: data.reach || [],
    notFollowed: data.notFollowed || [],
    changed: new Set(changed.flatMap((item) => item.files || (parts.has(item.part) ? [parts.get(item.part).code.path] : []))),
  };
}

const pathsOf = (routes) => new Set(routes.map(({ item }) => item.label.replace(/^\S+ /, '')));

// The routes of the app of a part, as true for each number. Null for the
// app itself, for the way in, which has each route, and with no route.
function appRoutes(part, world) {
  const app = (isCode(part) || part.folder) && nearestApp(part, world.parts);
  if (!app || app === part || part.facts.some((fact) => fact.name === 'urls')) return null;
  const { apps, routes } = world.reach;
  if (!apps.has(app)) {
    const all = new Set(insideParts(app.name, world.parts).concat(app));
    apps.set(app, routes.map(({ owner }) => all.has(owner)));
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
    runs.forEach((list, unsure) => {
      for (let at = 0; at < list.length; at += 2) {
        for (let number = list[at]; number <= list[at + 1]; number += 1) found.set(number, found.get(number) || !unsure);
      }
    });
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
  return { sure, unsure, many, words: size > 0 ? `${size} of ${plural(totals.get(mine), 'route', 'routes')}` : null };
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

// The routes by the code that answers them, as on the card of the way in.
function reachSection(part, world) {
  const changed = world.view === 'change';
  if (!changed && world.view !== 'impact') return null;
  const mark = changed && world.change && world.change.part(part.name);
  if (changed && !(mark && (mark.change === 'changed' || mark.change === 'new' || mark.changedInside))) return null;
  const mine = appRoutes(part, world);
  if (!mine) return null;
  const quiet = (text) => section('to-check', 'Addresses to check', null, element('p', 'none-here', text));
  if (!isFollowed(mine, world.reach)) {
    // Not for a library; the card has the routes of the part itself.
    return changed || nearestApp(part, world.parts).outputs.includes('library') || answers(part, world) ? null
      : quiet('The map does not know the addresses for this framework yet.');
  }
  const numbers = routeNumbers(part, world, changed);
  const used = usedWords(part, world, changed);
  const missing = missingWords(part, world);
  if (numbers.size === 0) return section('to-check', 'Addresses to check', null, [element('p', 'none-here', `The map found no route that uses ${used}.`), missing]);
  const { sure, unsure, many, words } = checkList(numbers, mine, world.reach);
  const rows = routeGroups(sure.concat(unsure)).sort((a, b) => Boolean(b.sure) - Boolean(a.sure));
  const mixed = sure.length > 0;
  const draw = (shown) => {
    const owners = [...new Set(shown.map((row) => row.owner))];
    return owners.map((owner) => routeGroup(owner, shown.filter((row) => row.owner === owner), world, !mixed));
  };
  const first = Math.min(REACH_ROWS, many ? rows.filter((row) => row.sure).length : rows.length);
  const hints = [
    mixed && `Each of these routes uses ${used}${unsure.length > 0 && !many ? '; with the word approximate, the code does not say it for sure' : ''}.`,
    many && `Many ${mixed ? 'other ' : ''}routes can use ${used}; the code does not say which.`,
    !mixed && !many && `Approximate: the code does not say that each of these routes uses ${used}.`,
  ];
  return section('to-check', 'Addresses to check', words, [
    element('p', 'route-hint', hints.filter(Boolean).join(' ')),
    draw(rows.slice(0, first)),
    rows.length > first && element('details', 'more-items', [element('summary', null, `+${rows.length - first} more`), draw(rows.slice(first))]),
    missing,
  ]);
}

const answers = (part, world) => insideParts(part.name, world.parts).concat(part)
  .some(({ entryPoints }) => entryPoints.some((item) => item.interface === 'rest'));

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
    if (!mine || !isFollowed(mine, world.reach)) continue;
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
