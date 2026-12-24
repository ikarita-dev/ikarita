// The cards of a request (33a): all routes of an App on the card of its way
// in, the files of a folder with their notes, and the card of a quiet box.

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
    why && section('about', 'Why it has no part on the map', null, element('p', null, `${why[0].toUpperCase()}${why.slice(1)}.`)),
    folderRows(part.quiet, world, (node) => node.why),
  ];
}

// The files of the settings and of the templates: which database a file
// chooses, and how many files use its settings (33a). Never a value.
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

// All routes of the App, by the code that answers them, each with the page
// that it shows (33a, "The routes").
function routesSection(part, world) {
  if (!part.facts.some((fact) => fact.name === 'urls')) return null;
  const app = nearestApp(part, world.parts);
  const groups = [...world.parts.values()].filter((owner) => nearestApp(owner, world.parts) === app).map((owner) => {
    const routes = new Map();
    for (const { interface: type, label, page = '—' } of owner.entryPoints) {
      const [method, path] = label.split(/ (.*)/s);
      if (type !== 'rest') continue;
      const key = `${path}\n${page}`;
      const route = routes.get(key) || { path, page, methods: '' };
      if (method !== 'ANY') route.methods += ` ${method}`;
      routes.set(key, route);
    }
    return { owner, routes: [...routes.values()].sort((a, b) => codeOrder(a.path, b.path)) };
  }).sort((a, b) => codeOrder(a.owner.code.path || '', b.owner.code.path || ''));
  const list = element('div');
  const field = element('input', 'route-field', null, { placeholder: 'Paste or type a URL', 'aria-label': 'Paste or type a URL', spellcheck: 'false' });
  const card = section('routes', 'All routes', '', [field, element('p', 'route-hint', 'At the left the URL, at the right the page that it shows (— is no page).'), list]);
  const words = (cls, text) => element('span', cls, text && breakable(text, /(?<=[/_])/));
  const draw = () => {
    const finds = routeFinder(field.value);
    const paths = new Set();
    list.replaceChildren(...groups.flatMap(({ owner, routes }) => {
      const found = routes.filter((route) => finds(route.path));
      found.forEach((route) => paths.add(route.path));
      return found.length > 0 ? element('div', 'route-group', [
        element('div', null, partLink(owner, 'owner', world.go)),
        found.map((route) => actionButton('route', [
          append(words('', route.path), element('span', 'route-method', route.methods)),
          words('route-page', route.page),
        ], () => world.go(owner.name), { title: `Select ${owner.label}` })),
      ]) : [];
    }));
    card.querySelector('.count-chip').textContent = paths.size;
    if (paths.size === 0) list.append(element('p', 'none-here', 'No route of this app has this URL.'));
  };
  field.addEventListener('input', draw);
  draw();
  return card;
}
