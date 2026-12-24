// The pages to check (33a, "What a change means"): the routes that reach a
// file, from the tool, which follows each route through the code.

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
    files: data.reach || [],
    changed: new Set(changed.flatMap((item) => item.files || (parts.has(item.part) ? [parts.get(item.part).code.path] : []))),
  };
}

const pathsOf = (routes) => new Set(routes.map(({ item }) => item.label.replace(/^\S+ /, '')));

// The routes that reach a part: null for an app whose requests the map
// does not follow, else { routes, sure, total }. `changed` counts only the
// changed files of the part. The way in and the app have each route.
function reachOf(part, world, changed) {
  const { routes, files, changed: own } = world.reach;
  const app = isCode(part) && nearestApp(part, world.parts);
  if (!app || app === part || part.facts.some((fact) => fact.name === 'urls')) return null;
  const all = new Set(insideParts(app.name, world.parts).concat(app));
  const mine = routes.map((route) => all.has(route.owner));
  if (!files.some(([, runs]) => runs.some((list) => mine[list[0]]))) return null;
  const folder = `${pathOf(part)}/`;
  const found = new Map();
  for (const [path, runs] of files) {
    if ((path !== part.code.path && !path.startsWith(folder)) || (changed && !own.has(path))) continue;
    runs.forEach((list, unsure) => {
      for (let at = 0; at < list.length; at += 2) {
        for (let number = list[at]; number <= list[at + 1]; number += 1) found.set(number, found.get(number) || !unsure);
      }
    });
  }
  const numbers = [...found.keys()].sort((a, b) => a - b);
  return {
    routes: numbers.map((number) => ({ ...routes[number], sure: found.get(number) })),
    total: pathsOf(routes.filter((route, number) => mine[number])).size,
  };
}

const reachWords = ({ routes, total }) => `${pathsOf(routes).size} of ${plural(total, 'route', 'routes')}`;

// The routes by the code that answers them, as on the card of the way in.
function reachSection(part, world) {
  const changed = world.view === 'change';
  if (!changed && world.view !== 'impact') return null;
  const mark = changed && world.change && world.change.part(part.name);
  if (changed && !(mark && (mark.change === 'changed' || mark.change === 'new' || mark.changedInside))) return null;
  const reach = reachOf(part, world, changed);
  if (!reach) return null;
  const { routes } = reach;
  if (routes.length === 0) return section('pages-to-check', 'Pages to check', null, element('p', 'none-here', 'The map found no route that uses it.'));
  const unsure = routes.filter((route) => !route.sure).length;
  const all = unsure === routes.length;
  const rows = routeGroups(routes);
  const draw = (shown) => {
    const owners = [...new Set(shown.map((row) => row.owner))];
    return owners.map((owner) => routeGroup(owner, shown.filter((row) => row.owner === owner), world, all));
  };
  const rest = rows.slice(REACH_ROWS);
  return section('pages-to-check', 'Pages to check', reachWords(reach), [
    element('p', 'route-hint', all ? 'Approximate: the code does not say that each of these routes uses it.'
      : `Each of these routes uses it${unsure > 0 ? '; with the word approximate, the code does not say it for sure' : ''}.`),
    draw(rows.slice(0, REACH_ROWS)),
    rest.length > 0 && element('details', 'more-items', [element('summary', null, `+${rest.length} more`), draw(rest)]),
  ]);
}
