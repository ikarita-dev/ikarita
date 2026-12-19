// The rows of the tree (12d; D167): they follow the folders of the
// repository, from the paths of the map data. No DOM code.

// The key of a folder row: `dir:` and the path of the folder. No stable
// name starts with `dir:` (02d).
const FOLDER_KEY = 'dir:';

// The folders of a root app are open at the start up to this many code
// parts on level 1 (12d).
const FEW_PARTS = 5;

// The names of the folders of a path of a file.
const folderOf = (file) => file.split('/').slice(0, -1);

// True when the stable name of a part is the folder of its code, as a Go
// module, not a crate (02d).
function isFolderPart(part) {
  const key = part.name.slice(part.name.indexOf(':') + 1);
  return key === (folderOf(part.code.path).join('/') || '.');
}

// The folder of an app as names (empty: the root): of its stable name,
// else above the last `src` of its code, else above `config` of a Rails
// app (D429), else of its code (04a).
function partFolder(part) {
  const folder = folderOf(part.code.path);
  if (isFolderPart(part)) return folder;
  if (/(^|\/)config\/application\.rb$/.test(part.code.path)) return folder.slice(0, -1);
  const src = folder.lastIndexOf('src');
  return src === -1 ? folder : folder.slice(0, src);
}

// The order of the rows under one row: rows with rows inside, rows with
// nothing inside, then parts that are not code; each by name, then key.
function rowOrder(a, b) {
  const group = (node) => (node.part && !isCode(node.part) ? 2 : (node.children.length > 0 ? 0 : 1));
  return (group(a) - group(b)) || codeOrder(a.label, b.label) || codeOrder(a.key, b.key);
}

// The rows of the tree for the parts of one view: { nodes, opened }.
// `carries`: the part of the root folder on the row of the repository.
function treeModel(repository, parts) {
  const nodes = new Map();
  const add = (key, fields) => {
    const node = { key, type: 'part', part: null, source: false, label: '', title: null, path: null, parent: null, children: [], carries: null, ...fields };
    nodes.set(key, node);
    return node;
  };
  const top = add('', { type: 'repository', label: repository, path: '' });
  const byName = new Map(parts.map((item) => [item.name, item]));
  const code = parts.filter((item) => item.parent === null && isCode(item));
  const roots = code.filter((item) => partFolder(item).length === 0);
  // The part of the root folder is one row with the repository, when it
  // is the only one (D167).
  const root = roots.length === 1 ? roots[0] : null;
  const hasInside = (name) => parts.some((item) => item.parent === name);
  // The key of the row of each folder that a part owns.
  const owner = new Map([['', '']]);
  const own = (pathText, key) => { if (!owner.has(pathText)) owner.set(pathText, key); };
  // The parts whose row goes under the row of another part, resolved
  // when each row exists.
  const under = [];
  // Each part that the walk up its folders places: its key, its folder,
  // and the depth and the row where the walk stops.
  const placed = [];

  if (root) {
    const file = folderOf(root.code.path);
    if (file[0] === 'src' && hasInside(root.name)) {
      add(root.name, { part: root, source: true, parent: '', label: `${file[0]}/`, path: file[0], title: `${root.word} ${root.label}: its code is in ${file[0]}/` });
      own(file[0], root.name);
    } else {
      top.carries = root.name;
    }
  }
  for (const item of code) {
    if (roots.length > 1 && roots.includes(item)) add(item.name, { part: item, parent: '' });
    if (roots.includes(item)) continue;
    const folder = partFolder(item);
    add(item.name, { part: item, path: folder.join('/') });
    own(folder.join('/'), item.name);
    placed.push([item.name, folder, 0, '']);
  }
  for (const item of parts) {
    if (item.parent === null) {
      if (!isCode(item)) add(item.name, { part: item, parent: '' });
      continue;
    }
    const app = byName.get(item.parent);
    if (!isFolderPart(item) || !app || app.parent !== null || (roots.length > 1 && roots.includes(app))) {
      add(item.name, { part: item });
      under.push([item.name, item.parent]);
      continue;
    }
    const base = partFolder(app);
    const folder = folderOf(item.code.path);
    add(item.name, { part: item, path: folder.join('/') });
    if (folder.length === base.length) under.push([item.name, app.name]);
    else {
      own(folder.join('/'), item.name);
      placed.push([item.name, folder, base.length, app.name]);
    }
  }
  const rowOf = (name) => (nodes.has(name) ? name : '');
  for (const [key, parent] of under) nodes.get(key).parent = rowOf(parent);
  // The row above a folder: the nearest owned folder above it, else a new
  // folder row; the row of the stop at its depth.
  const above = (folder, stop, stopKey) => {
    const at = folder.length - 1;
    if (at <= stop) return stopKey;
    const pathText = folder.slice(0, at).join('/');
    if (owner.has(pathText)) return owner.get(pathText);
    const key = `${FOLDER_KEY}${pathText}`;
    if (!nodes.has(key)) {
      add(key, { type: 'folder', label: `${folder[at - 1]}/`, path: pathText, title: `folder ${pathText}/` });
      nodes.get(key).parent = above(folder.slice(0, at), stop, stopKey);
    }
    return key;
  };
  for (const [key, folder, stop, stopName] of placed) nodes.get(key).parent = above(folder, stop, rowOf(stopName));
  for (const node of nodes.values()) if (node.key !== '') nodes.get(node.parent).children.push(node.key);

  // A folder row whose only row inside is a folder row is one row with it.
  const compact = (key) => {
    const node = nodes.get(key);
    node.children = node.children.map((child) => {
      let folder = nodes.get(child);
      while (folder.type === 'folder' && folder.children.length === 1 && nodes.get(folder.children[0]).type === 'folder') {
        const inner = nodes.get(folder.children[0]);
        inner.label = `${folder.label}${inner.label}`;
        inner.parent = key;
        nodes.delete(folder.key);
        folder = inner;
      }
      return folder.key;
    });
    node.children.forEach(compact);
  };
  compact('');

  for (const node of nodes.values()) {
    if (node.type !== 'part' || node.source) continue;
    node.title = partName(node.part);
    node.label = node.part.label;
    // The name of a part that is a folder does not repeat the folder of the
    // row above it (D167).
    const parentPath = nodes.get(node.parent).path;
    if (isCode(node.part) && isFolderPart(node.part) && node.path !== null && parentPath !== null && node.path !== parentPath
      && (parentPath === '' || node.path.startsWith(`${parentPath}/`))) {
      node.label = parentPath === '' ? node.path : node.path.slice(parentPath.length + 1);
    }
  }
  for (const node of nodes.values()) node.children.sort((a, b) => rowOrder(nodes.get(a), nodes.get(b)));

  // Open at the start: each folder row not inside a part, and the root app
  // folders with few code parts (12d).
  const few = code.length <= FEW_PARTS;
  const opened = [];
  const walk = (key, free) => {
    const node = nodes.get(key);
    const leads = (inner) => inner.part && inner.part.parent === null && isCode(inner.part) && !inner.source;
    const holdsTop = (inner) => leads(inner) || inner.children.some((child) => holdsTop(nodes.get(child)));
    if (free && node.type === 'folder' && (few || holdsTop(node))) opened.push(key);
    if (node.source && few) opened.push(key);
    for (const child of node.children) walk(child, free && (node.type !== 'part' || node.key === ''));
  };
  walk('', true);
  return { nodes, opened };
}
