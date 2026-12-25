// The cards of a request (33a): the routes, the files of a folder, and a
// quiet box.

// The rows of a folder in the list; `note` gives the words of a row.
function folderRows(node, world, note) {
  const rows = node.children.map((key) => {
    const child = world.nodes.get(key);
    const words = note(child);
    return element('li', null, [child.part ? partLink(child.part, 'inside-part', world.show) : pathName(child.label, 'row-name'),
      words && element('span', 'item-text', words)]);
  });
  return rows.length > 0 && section('inside-items', 'Inside', rows.length, longList('inside-list rows', rows));
}

// The card of a top folder with no part: its reason and its rows (D759).
function quietSections(part, world) {
  const { why } = part.quiet;
  return [
    reachSection(part, world),
    why && section('about', 'Why it has no part on the map', null, element('p', null, `${why[0].toUpperCase()}${why.slice(1).replace(/\.$/, '')}.`)),
    folderRows(part.quiet, world, (node) => routeCount(node, world) || node.why),
  ];
}

// The files of the settings and of the templates (33a): never a value.
function filesSection(part, world) {
  const node = /^(config|template)-folder:/.test(part.name) && world.nodes.get(part.name);
  if (!node) return null;
  const users = new Map();
  for (const { from, to, found } of world.relations) {
    if (to !== part.name) continue;
    for (const { fact, name } of found) if (fact === 'uses-setting') users.set(name, (users.get(name) || new Set()).add(from));
  }
  return folderRows(node, world, (child) => {
    if (child.folder) return child.part ? '' : child.why;
    const path = `${pathOf(part)}/${child.label}`;
    const chosen = [...world.parts.values()].filter((item) => item.role === 'data' && chooser(item) === path).map((item) => item.label);
    const count = (users.get(path) || []).size;
    return [chosen.length > 0 && `chooses ${chosen.join(', ')}`, count && plural(count, 'part uses it', 'parts use it')].filter(Boolean).join(' · ');
  });
}

// The file that sets the engine of a data store, or undefined.
function chooser(part) {
  return (part.facts.find((fact) => fact.name === 'schema' || fact.name === 'default-of') || {}).value;
}

const nearestApp = (part, parts) => [part, ...partsAbove(part, parts)].find((up) => up.role === 'app');

// The route with the path of an address, where `{x}` and `*` stand for any
// text, or a path with this text.
function routeFinder(text) {
  const asked = text.trim().replace(/^[a-z]+:\/\/[^/]*/i, '').replace(/[?#].*$/, '').replace(/(.)\/$/, '$1').toLowerCase();
  return (path) => {
    // Each second piece stands for any text.
    const pattern = path.toLowerCase().split(/(\/?\{[^}]*\}|\*+)/).map((piece, at) => (at % 2 === 0 ? piece.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
      : piece[0] === '*' ? '.*' : piece.endsWith('?}') ? '(/?[^/]+)?' : `${piece[0] === '/' ? '/' : ''}[^/]+`)).join('');
    return path.toLowerCase().includes(asked) || new RegExp(`^${pattern}/?$`).test(asked);
  };
}

// One row for each address and page of the code that answers: the methods
// of the address together, the rows by the file of the code.
function routeGroups(routes) {
  const rows = new Map();
  for (const { owner, item: { label, page = '—' }, sure } of routes) {
    const [method, path] = label.split(/ (.*)/s);
    const key = `${owner.name}\n${path}\n${page}`;
    const row = rows.get(key) || { owner, path, page, methods: '' };
    row.sure ||= sure;
    if (method !== 'ANY') row.methods += ` ${method}`;
    rows.set(key, row);
  }
  return [...rows.values()].sort((a, b) => codeOrder(a.owner.code.path || '', b.owner.code.path || '') || codeOrder(a.path, b.path));
}

// The code, then each of its routes; `quiet` names no approximate row, and
// `paged` says that the map knows the page of a route, or that it has none.
function routeGroup(owner, rows, world, quiet, paged, path) {
  const words = (cls, text) => element('span', cls, breakable(text, /(?<=[/_])/));
  return element('div', 'route-group', [
    element('div', null, [partLink(owner, 'owner', world.go), path && words('owner-path', path)]),
    rows.map(({ path, page, methods, sure }) => actionButton('route', [
      append(words('', path), element('span', 'route-method', [methods, !quiet && !sure && ' approximate'])),
      paged && words('route-page', page),
    ], () => world.go(owner.name), { title: `Select ${owner.label}` })),
  ]);
}

// A group for each owner; owners with one name (`http.rs` of two folders)
// have the path of their code too.
function ownerGroups(rows, world, quiet = true, paged = true) {
  const owners = [...new Set(rows.map((row) => row.owner))];
  const isRepeated = ({ label }) => owners.filter((owner) => owner.label === label).length > 1;
  return owners.map((owner) => routeGroup(owner, rows.filter((row) => row.owner === owner), world, quiet, paged, isRepeated(owner) && owner.code.path));
}

// All routes of the App, by the code that answers them, each with the page
// that it shows (33a, "The routes").
function routesSection(part, world) {
  if (!part.facts.some((fact) => fact.name === 'urls')) return null;
  const app = nearestApp(part, world.parts);
  const rows = routeGroups(world.reach.routes.filter(({ owner }) => nearestApp(owner, world.parts) === app));
  const list = element('div');
  const field = element('input', 'route-field', null, { placeholder: 'Paste or type a URL', 'aria-label': 'Paste or type a URL', spellcheck: 'false' });
  const card = section('routes', 'All routes', '', [field, element('p', 'route-hint', 'At the left the URL, at the right the page that it shows (— is no page).'), list]);
  const draw = () => {
    const finds = routeFinder(field.value);
    const found = rows.filter((row) => finds(row.path));
    list.replaceChildren(...ownerGroups(found, world));
    const { size } = new Set(found.map((row) => row.path));
    card.querySelector('.count-chip').textContent = size;
    if (size === 0) list.append(element('p', 'none-here', 'No route of this app has this URL.'));
  };
  field.addEventListener('input', draw);
  draw();
  return card;
}
