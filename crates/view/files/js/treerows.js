// The rows of the list "Parts" (12d, D750): the tree of the repository in
// the snapshot (14a, "The list Parts"), which has the order of the file
// list of GitHub. No DOM code.

// The text of a row: `<reason><sign>/<name>`, a folder with a final `/`.
const ROW_TEXT = /^(?:(\d*)([-+~?]?)\/)?(.+?)(\/?)$/s;

// The key of the row above the parts that are no folder and no file. The
// key of a folder is `dir:<path>`, of a file `/<path>`, of a row with a
// part the name of the part.
const OUTSIDE = '//';

// The rows of now, or with `changed` also those of the compared point.
// Gives a part the path of its code, which only its row has.
function treeModel(data, changed) {
  const { words, rows } = data.tree;
  const parts = [...data.now.parts, ...(data.change ? data.change.removedParts : [])];
  const left = new Set(changed ? parts : data.now.parts);
  const nodes = new Map();
  // The rows of the folders by their path (D759).
  const folders = new Map();
  const add = (parent, key, label, fields) => {
    const node = { key, parent, keys: [key], label, why: '', title: '', part: null, folder: false, sign: '', children: [], ...fields };
    node.steps = [{ name: label, part: node.part, title: node.title }];
    nodes.set(key, node);
    if (parent !== null) nodes.get(parent).children.push(key);
    return node;
  };
  const addPart = (parent, part) => add(parent, part.name, part.label, { part, alone: true, title: partName(part) });
  // The parts of one row: the first is the row, each other one is under it.
  const own = (list) => list.map((at) => (left.delete(parts[at]) ? parts[at] : null));
  const under = (key, list) => list.forEach((part) => { if (part) addPart(key, part).why = part.word; });
  const numbers = (list, at) => {
    let end = at;
    while (typeof list[end] === 'number') end += 1;
    return list.slice(at, end);
  };
  const read = (parent, items, above, owner) => {
    for (let i = 0; i < items.length; i += 1) {
      const folder = Array.isArray(items[i]);
      const list = folder ? items[i] : items;
      const start = folder ? 1 : i + 1;
      const [, word, sign, name, slash] = ROW_TEXT.exec(list[start - 1]);
      const found = numbers(list, start);
      if (!folder) i += found.length;
      if (sign === '-' && !changed) continue;
      const path = above + name;
      const [part = null, ...more] = own(found);
      if (!folder) for (const item of [part, ...more]) if (item && !item.code.path) item.code.path = path;
      // A part whose name is not the name of its row says it.
      const same = part && [path, path.replace(/\.\w+$/, '')].some((text) => `/${text}`.endsWith(`/${part.label}`));
      const why = part ? [!same && part.label, words[word]].filter(Boolean).join(', ')
        : (words[word] ?? (folder || !owner ? '' : `part of ${partName(owner)}`));
      const node = add(parent, part ? part.name : `${folder ? 'dir:' : '/'}${path}`, name + slash,
        { part, folder, sign, why, title: [path + slash, part ? partName(part) : why].filter(Boolean).join(' · ') });
      if (folder) folders.set(path, node.key);
      under(node.key, more);
      if (folder) read(node.key, list.slice(start + found.length), `${path}/`, part || owner);
    }
  };
  const first = numbers(rows, 0);
  const [root = null, ...more] = own(first);
  const top = add(null, '', data.repository, { carries: root && root.name });
  under('', more);
  read('', rows.slice(first.length), '', root);
  if (left.size > 0) {
    add(null, OUTSIDE, 'Outside the folder');
    [...left].sort((a, b) => codeOrder(a.label, b.label) || codeOrder(a.name, b.name)).forEach((part) => addPart(OUTSIDE, part));
  }

  // A folder whose only row is a folder is one row with it, as on GitHub;
  // each part of the row is on its name in `steps`. A folder with files
  // that are not listed is its own row.
  const chain = (parent) => {
    parent.children = parent.children.map((key) => {
      let node = nodes.get(key);
      while (node.folder && node.children.length === 1) {
        const inner = nodes.get(node.children[0]);
        if (!inner.folder || / not listed$/.test(node.why)) break;
        inner.label = node.label + inner.label;
        inner.steps.unshift(...node.steps);
        inner.keys.unshift(...node.keys);
        inner.parent = parent.key;
        if (node.part && !inner.part) ({ key: inner.key, part: inner.part, why: inner.why, title: inner.title } = node);
        for (const one of inner.keys) nodes.set(one, inner);
        node = inner;
      }
      chain(node);
      return node.key;
    });
    parent.bare = !parent.part && parent.children.every((key) => nodes.get(key).bare);
  };
  chain(top);
  if (nodes.has(OUTSIDE)) chain(nodes.get(OUTSIDE));

  // Open at the start: each folder with no part above an App (12d).
  const opened = ['', OUTSIDE];
  const leads = (key) => {
    const node = nodes.get(key);
    if (node.part) return node.part.role === 'app';
    const found = node.children.map(leads).includes(true);
    if (found && key !== '') opened.push(key);
    return found;
  };
  leads('');
  return { nodes, folders, opened };
}
