// The cards of a request (33a): the routes, the files of a folder, and a
// quiet box.

// The path of a row with no part.
const pathOfRow = ({ key, folder }) => `${key.replace(/^(dir:|\/)/, '')}${folder ? '/' : ''}`;

// The rows of a folder in the list; `note` gives the words of a row. A click
// on a row does what it does in the list: a part and a folder with a box show
// their card, another folder shows its rows, and a file opens. Words that only
// repeat the reason of the folder do not show.
const listRows = (node, world, note) => longList('inside-list rows', node.children.map((key) => {
  const child = world.nodes.get(key);
  const { part, children, folder, label } = child;
  const words = note(child);
  const end = words && words !== node.why && span('item-text', words);
  const name = pathName(label, 'row-name');
  let own = part ? partLink(part, 'inside-part', world.show) : world.parts.has(key) && actionButton('part-link', name, () => world.show(key));
  if (!own && children.length > 0) {
    own = moreRows([span('chev', '›', UNSAID), name, end], null);
    on(own, 'toggle', () => append(own, listRows(child, world, note)), { once: true });
    return li(null, own);
  }
  own ||= openNode(world, { path: pathOfRow(child), line: null }, name, 'part-link');
  if (own?.href && (folder || !world.read)) own.append(outSign());
  return li(null, [own || name, end]);
}));
const folderRows = (node, world, note) => node.children.length > 0 && section('inside-items', 'Inside', node.children.length, listRows(node, world, note));

// The card of a top folder with no part: its reason and its rows (D759).
function quietSections(part, world) {
  const { why } = part.quiet;
  return [
    reachSection(part, world),
    why && section('about', 'Why it has no part on the map', null, para(null, `${why[0].toUpperCase()}${why.slice(1).replace(/\.$/, '')}.`)),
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
    const path = pathOfRow(child);
    const chosen = [...world.parts.values()].filter((item) => item.role === 'data' && chooser(item) === path).map((item) => item.label);
    const count = (users.get(path) || []).size;
    return dotted([chosen.length > 0 && `chooses ${chosen.join(', ')}`, count && plural(count, 'part uses it', 'parts use it')]);
  });
}

// The file that sets the engine of a data store with no line, or undefined.
const chooser = (part) => part.facts.find((fact) => fact.name === 'schema' || fact.name === 'default-of')?.value.replace(/:\d+$/, '');

const nearestApp = (part, parts) => [part, ...partsAbove(part, parts)].find((up) => up.role === 'app');
// The picture that shows an address: the one of its App, when it has one.
const pictureOfAddress = ({ owner }, parts, levels) => [nearestApp(owner, parts)?.name].find((name) => levels.has(name));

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

// One row for each address, page and function that answers: the methods of
// the address that run the same code together, the rows by the file of the
// code. `number` is the first route of the row that the map can follow.
function routeGroups(routes, ways) {
  const rows = new Map();
  for (const { owner, item: { label, page = '—' }, number } of routes) {
    // The label of a page is only its address.
    const [method, path] = label.includes(' ') ? label.split(/ (.*)/s) : ['ANY', label];
    const code = ways.code.get(number);
    const key = [owner.name, path, page, code?.path, code?.name].join('\n');
    const row = rows.get(key) || { owner, path, page, methods: '', number: ways.routes.has(number) ? number : null };
    if (method !== 'ANY') row.methods += ` ${method}`;
    rows.set(key, row);
  }
  return [...rows.values()].sort((a, b) => codeOrder(a.owner.code.path || '', b.owner.code.path || '') || codeOrder(a.path, b.path));
}

// The address of a route as its row says it.
function routeTitle(number, { reach, ways }) {
  const { owner, item } = reach.routes[number];
  const row = routeGroups(reach.routes.filter((route) => route.owner === owner), ways).find((own) => own.number === number);
  return row ? `${row.methods} ${row.path}`.trim() : item.label;
}

// The title of each address that a click follows; the style knows it too.
const FOLLOW = 'Follow this address';

// A route with no number has no way to follow: its code is selected.
const followRoute = (owner, number, world) => (event) => (number === null ? world.go(owner.name) : world.follow(number, event.detail === 0));

// The code, then each of its routes; `paged` says that the map knows the page
// of a route, or that it has none.
// Owners with one name (`http.rs` of two folders) have the path of their
// code too. A click on a route follows it (35a), when the map can.
function routeList(rows, world, paged = true) {
  const words = (cls, text) => span(cls, breakable(text, /(?<=[/_])/));
  const owners = [...new Set(rows.map((row) => row.owner))];
  return owners.map((owner) => {
    const own = rows.filter((row) => row.owner === owner);
    // The file has the look of a link only when no address below it is one.
    const cls = own.some(({ number }) => number !== null) ? 'owner' : 'owner link';
    return div('route-group', [
      div(null, [partLink(owner, cls, world.go), owners.some((other) => other !== owner && other.label === owner.label) && span('owner-path', placeNode(world, { path: owner.code.path, line: null }, false, undefined, 'place'))]),
      own.map(({ path, page, methods, number }) => actionButton('route', [
        span(null, [words('route-url', path), span('route-method', methods)]),
        paged && words('route-page', page),
      ], followRoute(owner, number, world), { title: number === null ? `Select ${owner.label}` : FOLLOW })),
    ]);
  });
}

// A section with the field that finds an address and its list (33a):
// `rowsOf(finds)` gives how many the field finds and their rows, and `cls`
// is the class of an address in a row.
function findSection(name, title, hint, rowsOf, cls) {
  const list = element('div');
  const field = element('input', 'route-field', null, { placeholder: 'Paste or type a URL', 'aria-label': 'Paste or type a URL', spellcheck: 'false' });
  const card = section(name, title, '', [field, hint, list]);
  const draw = () => {
    const [size, rows] = rowsOf(routeFinder(field.value));
    list.replaceChildren();
    append(list, size > 0 ? rows : noneHere('No route of this app has this URL.'));
    pick(card, '.count-chip').textContent = size;
  };
  on(field, 'input', draw);
  // Enter follows the only address that is left (35a). An address for each
  // other URL (`/*`) does not count beside one.
  on(field, 'keydown', (event) => {
    const all = nodes(list, cls);
    const only = all.length > 1 ? all.filter((row) => !row.textContent.includes('*')) : all;
    if (event.key !== 'Enter' || only.length !== 1) return;
    // The same key must not press the button that gets the focus.
    event.preventDefault();
    only[0].click();
  });
  draw();
  return card;
}

// All routes of the App, by the code that answers them, each with the page
// that it shows (33a, "The routes"). The number on the box is only the one of
// the file of the routes: the hint says how many are in other files.
function routesSection(part, world) {
  if (!hasFact(part, 'urls')) return null;
  const app = nearestApp(part, world.parts);
  const rows = routeGroups(world.reach.routes.filter(({ owner, left }) => !left && nearestApp(owner, world.parts) === app), world.ways);
  // Only some frameworks name the page of a route.
  const paged = rows.some(({ page }) => page !== '—');
  const hint = paged && para('route-hint', 'At the left the URL, at the right the page that it shows (— is no page).');
  const own = parseInt(hasFact(part, 'urls').value, 10);
  const others = new Set(rows.map((row) => row.path)).size - own;
  const where = others > 0 && para('route-hint', `${part.label} has ${own} of them. ${others === 1 ? '1 is in another file' : `${others} are in other files`}.`);
  return findSection('routes', 'All routes', [where, hint], (finds) => {
    const found = rows.filter((row) => finds(row.path));
    return [new Set(found.map((row) => row.path)).size, routeList(found, world, paged)];
  }, '.route');
}
