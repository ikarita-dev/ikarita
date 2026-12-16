// The tree of parts in the aside (12d): the drawing of the rows of
// `treeModel`, their looks, the expanded rows, the clicks, the keys, and
// the mark between the tree and the map.

// The icon of a kind, 14 × 11 px: the shapes of the boxes, small (12d).
function kindIcon(kind) {
  const paths = {
    crate: [roundedRectangle(14, 11, 3.2)],
    module: [roundedRectangle(14, 11, 0.6)],
    'go-module': ['M3 0H11L14 3V8L11 11H3L0 8V3Z'],
    'go-package': ['M0 0H10L14 4V11H0Z', 'M10 0V4H14'],
  }[kind] || ['M0 2.4A7 2.4 0 0 1 14 2.4V8.6A7 2.4 0 0 1 0 8.6Z', 'M0 2.4A7 2.4 0 0 0 14 2.4'];
  return svgElement('svg', { class: 'icon', width: 14, height: 11, 'aria-hidden': 'true' },
    paths.map((d, at) => svgElement('path', at ? { class: 'extra', d } : { d })));
}

// The icon of a folder row: the outline of a folder with a tab, not
// filled, so that it is not a part (12d, D167).
function folderIcon() {
  return svgElement('svg', { class: 'icon folder-icon', width: 14, height: 11, 'aria-hidden': 'true' },
    [svgElement('path', { d: 'M0.5 0.5H5L6.5 2.5H13.5V10.5H0.5Z' }), svgElement('path', { d: 'M0.5 4H13.5' })]);
}

// The quiet mark of a closed folder row with a marked part inside (12c,
// "The marks in the tree"): `~` in the change view, `▲` and `▼` in the
// impact view; null when nothing inside has a mark.
function folderMark(view, marks) {
  if (marks.length === 0) return null;
  if (view === 'change') return { cls: 'm-changed', word: `${CHANGED_INSIDE} this folder`, sign: '~', light: true };
  const usedBy = marks.some((mark) => mark.cls === 'i-usedby');
  const uses = marks.some((mark) => mark.cls === 'i-uses');
  return {
    cls: usedBy ? 'i-usedby' : 'i-uses',
    word: `${[usedBy && USED_BY, uses && USES].filter(Boolean).join(', ')} · inside this folder`,
    sign: `${usedBy ? '▲' : ''}${uses ? '▼' : ''}`,
    light: true,
  };
}

// `world` gives the repository, the parts of now and the removed parts by
// name, and the actions: show (null: level 1), open, canOpen, light and
// markOf.
function makeTree(aside, world) {
  const tree = element('div', 'tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  aside.replaceChildren(element('div', 'aside-label', 'Parts'), tree);
  // The rows of the views: the removed parts have rows only in the change
  // view (12d).
  const now = [...world.parts.values()];
  const models = {
    plain: treeModel(world.repository, now),
    change: treeModel(world.repository, [...now, ...world.removed.values()]),
  };
  const expanded = new Set(['', ...models.plain.opened, ...models.change.opened]);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const model = () => (state.view === 'change' ? models.change : models.plain);
  const nodeOf = (key) => model().nodes.get(key);
  // The key of the row of a part: its own row, or the row of the
  // repository for the part of the root folder that has none.
  const keyOf = (name) => (nodeOf(name) ? name : (nodeOf('').carries === name ? '' : null));
  const rowOf = (key) => (key === null ? null : tree.querySelector(`[data-key="${CSS.escape(key)}"]`));
  const rows = () => [...tree.querySelectorAll('.row')];
  // The keys of the rows above a part, from the repository down.
  const above = (name) => {
    const keys = [];
    const start = nodeOf(keyOf(name));
    for (let node = start && start.parent !== null ? nodeOf(start.parent) : null; node; node = node.parent === null ? null : nodeOf(node.parent)) {
      keys.unshift(node.key);
    }
    return keys;
  };
  // The marks of the parts below a row.
  const marksBelow = (key) => nodeOf(key).children.flatMap((child) => {
    const mark = nodeOf(child).part ? world.markOf(child) : null;
    return [...(mark ? [mark] : []), ...marksBelow(child)];
  });
  const isOpen = (node) => node.key === state.open || (node.key === '' && (state.open === null || state.open === node.carries));
  const isFolder = (node) => node.type === 'folder' || node.source;

  function name(node) {
    if (!isFolder(node)) return element('span', 'name', node.label, { title: node.title });
    return element('span', 'name', [node.label.slice(0, -1), element('span', 'slash', '/')], { title: node.title });
  }

  function row(node, depth) {
    const key = node.key;
    const attributes = { 'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1 };
    const has = node.children.length > 0;
    if (has) attributes['aria-expanded'] = String(expanded.has(key));
    const item = element('div', ['row', isFolder(node) && 'folder', node.source && 'source'].filter(Boolean).join(' '), null, attributes);
    item.style.paddingLeft = `${8 + 13 * depth}px`;
    item.classList.toggle('open', isOpen(node));
    if (node.type === 'repository') {
      item.classList.add('repository');
      const mark = node.carries === null ? null : world.markOf(node.carries);
      append(item, [element('span', 'repo-icon', null, { 'aria-hidden': 'true' }), element('span', 'name', node.label),
        mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word })]);
      return item;
    }
    const chevron = element('span', `chev${has ? '' : ' none'}${expanded.has(key) ? ' turned' : ''}`, has ? '›' : null, { 'aria-hidden': 'true' });
    const closedFolder = node.type === 'folder' && !expanded.has(key) && state.view !== 'structure';
    const mark = node.part ? world.markOf(key) : (closedFolder ? folderMark(state.view, marksBelow(key)) : null);
    append(item, [chevron, isFolder(node) ? folderIcon() : kindIcon(node.part.kind), name(node),
      mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word })]);
    item.classList.toggle('removed', world.removed.has(key));
    item.classList.toggle('selected', key === state.sel);
    item.setAttribute('aria-selected', String(key === state.sel));
    if (key === state.open) item.setAttribute('aria-current', 'location');
    return item;
  }

  function render() {
    const focused = tree.contains(document.activeElement);
    const items = [];
    const walk = (node, depth) => {
      items.push(row(node, depth));
      if (expanded.has(node.key)) for (const child of node.children) walk(nodeOf(child), depth + 1);
    };
    walk(nodeOf(''), 0);
    tree.replaceChildren(...items);
    focusKey = [focusKey, keyOf(state.sel), keyOf(state.open), ''].find((key) => key !== null && rowOf(key));
    rowOf(focusKey).tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  // A box under the pointer marks the row of its part, or with a dashed
  // line its nearest row that shows (D94).
  function markFromMap(part, on) {
    for (const item of tree.querySelectorAll('.lit, .hint')) item.classList.remove('lit', 'hint');
    lit = on ? part : null;
    if (!on) return;
    if (rowOf(keyOf(part))) rowOf(keyOf(part)).classList.add('lit');
    else {
      const key = above(part).reverse().find((item) => rowOf(item));
      if (key !== undefined) rowOf(key).classList.add('hint');
    }
  }

  // A row shows in the aside: only the aside scrolls, never the page or a
  // page around a frame, as `scrollIntoView` would (D169).
  function reveal(item) {
    const area = aside.getBoundingClientRect();
    const box = item.getBoundingClientRect();
    if (box.top < area.top) aside.scrollTop -= Math.ceil(area.top - box.top);
    else if (box.bottom > area.bottom) aside.scrollTop += Math.ceil(box.bottom - area.bottom);
  }

  // A new position: the rows above the open and the selected part expand,
  // and the row of the selected part (else the open part, else the
  // repository) scrolls into the aside.
  function show(next) {
    const moved = next.open !== state.open || next.sel !== state.sel;
    state = next;
    if (moved) {
      for (const part of [state.open, state.sel]) if (part !== null) above(part).forEach((key) => expanded.add(key));
      if (!tree.contains(document.activeElement)) focusKey = null;
    }
    render();
    if (moved) reveal(rowOf([keyOf(state.sel), keyOf(state.open), ''].find((key) => key !== null && rowOf(key))));
  }

  function toggle(key) {
    if (!expanded.delete(key)) expanded.add(key);
    focusKey = key;
    render();
  }
  // A click on a row: a folder opens or closes; a part shows; the
  // repository goes to level 1 (12d).
  const act = (key) => {
    focusKey = key;
    if (nodeOf(key).type === 'folder') toggle(key);
    else world.show(key === '' ? null : key);
  };
  const canOpen = (key) => Boolean(nodeOf(key).part) && world.canOpen(key);
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  // The second click of a double click: the first click drew the rows
  // again, so the browser sends no `dblclick`; `detail` counts the clicks.
  // It opens a part with parts inside, and does not close a folder again.
  tree.addEventListener('click', (event) => {
    const item = event.target.closest('.row');
    if (!item) return;
    const key = item.dataset.key;
    const chevron = event.target.closest('.chev:not(.none)');
    if (event.detail === 2 && !event.target.closest('.chev')) {
      if (canOpen(key)) world.open(key, false);
      if (canOpen(key) || nodeOf(key).type === 'folder') return;
    }
    if (event.detail > 1 && nodeOf(key).type === 'folder') return;
    if (chevron) toggle(key);
    else act(key);
  });
  tree.addEventListener('keydown', (event) => {
    const item = event.target.closest('.row');
    if (!item || event.ctrlKey || event.metaKey || event.altKey) return;
    const all = rows();
    const at = all.indexOf(item);
    const key = item.dataset.key;
    const has = item.hasAttribute('aria-expanded');
    const open = expanded.has(key) && has;
    const parent = nodeOf(key).parent;
    const action = {
      ArrowDown: () => focusRow(all[at + 1]),
      ArrowUp: () => focusRow(all[at - 1]),
      Home: () => focusRow(all[0]),
      End: () => focusRow(all[all.length - 1]),
      ArrowRight: () => (open ? focusRow(all[at + 1]) : has && toggle(key)),
      ArrowLeft: () => (open && key !== '' ? toggle(key) : parent !== null && focusRow(rowOf(parent))),
      Enter: () => (canOpen(key) ? world.open(key, true) : act(key)),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
  });
  const pointer = (on) => (event) => {
    const item = event.target.closest('.row');
    if (item && item.dataset.key && nodeOf(item.dataset.key).part && !(event.relatedTarget && item.contains(event.relatedTarget))) {
      world.light(item.dataset.key, on);
    }
  };
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    tree.addEventListener(type, pointer(on));
  }
  return { show, markFromMap };
}
