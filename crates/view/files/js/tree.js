// The tree of parts in the aside (12d): the rows, their order and looks,
// the expanded rows, the clicks, the keys, and the mark between the tree
// and the map.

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

// Under one row: the code parts, then the data stores; by label in byte
// order, then by stable name.
function treeOrder(a, b) {
  return (isDataStore(a) - isDataStore(b)) || codeOrder(a.label, b.label) || codeOrder(a.name, b.name);
}

// `world` gives the repository, the parts of now and the removed parts by
// name, and the actions: show (null: level 1), open, canOpen, light and
// markOf.
function makeTree(aside, world) {
  const tree = element('div', 'tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  aside.replaceChildren(element('div', 'aside-label', 'Parts'), tree);
  const children = new Map();
  for (const part of [...world.parts.values(), ...world.removed.values()]) {
    const key = part.parent === null ? '' : part.parent;
    children.set(key, [...(children.get(key) || []), part]);
  }
  for (const list of children.values()) list.sort(treeOrder);
  const expanded = new Set(['']);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const partOf = (name) => world.parts.get(name) || world.removed.get(name);
  const below = (key) => (children.get(key) || [])
    .filter((part) => state.view === 'change' || !world.removed.has(part.name));
  const rowOf = (key) => tree.querySelector(`[data-key="${CSS.escape(key)}"]`);
  const rows = () => [...tree.querySelectorAll('.row')];
  // The keys of the rows above a part, from the repository down.
  const above = (name) => {
    const keys = [];
    for (let part = partOf(name); part; part = part.parent === null ? null : partOf(part.parent)) {
      keys.unshift(part.parent === null ? '' : part.parent);
    }
    return keys;
  };

  function row(key, part, depth) {
    const node = element('div', 'row', null, { 'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1 });
    node.style.paddingLeft = `${8 + 13 * depth}px`;
    if (below(key).length > 0) node.setAttribute('aria-expanded', String(expanded.has(key)));
    if (part === null) {
      node.classList.add('repository');
      node.classList.toggle('open', state.open === null);
      append(node, [element('span', 'repo-icon', null, { 'aria-hidden': 'true' }), element('span', 'name', world.repository)]);
      return node;
    }
    const has = node.hasAttribute('aria-expanded');
    const chevron = element('span', `chev${has ? '' : ' none'}${expanded.has(key) ? ' turned' : ''}`, has ? '›' : null, { 'aria-hidden': 'true' });
    const mark = world.markOf(key);
    append(node, [chevron, kindIcon(part.kind), element('span', 'name', part.label, { title: `${kindWord(part)} ${part.label}` }),
      mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word })]);
    node.classList.toggle('removed', world.removed.has(key));
    node.classList.toggle('open', key === state.open);
    node.classList.toggle('selected', key === state.sel);
    node.setAttribute('aria-selected', String(key === state.sel));
    if (key === state.open) node.setAttribute('aria-current', 'location');
    return node;
  }

  function render() {
    const focused = tree.contains(document.activeElement);
    const nodes = [];
    const walk = (key, part, depth) => {
      nodes.push(row(key, part, depth));
      if (expanded.has(key)) for (const child of below(key)) walk(child.name, child, depth + 1);
    };
    walk('', null, 0);
    tree.replaceChildren(...nodes);
    focusKey = [focusKey, state.sel, state.open, ''].find((key) => key !== null && rowOf(key));
    rowOf(focusKey).tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  // A box under the pointer marks the row of its part, or with a dashed
  // line its nearest row that shows (D94).
  function markFromMap(name, on) {
    for (const node of tree.querySelectorAll('.lit, .hint')) node.classList.remove('lit', 'hint');
    lit = on ? name : null;
    if (!on) return;
    if (rowOf(name)) rowOf(name).classList.add('lit');
    else {
      const key = above(name).reverse().find((item) => rowOf(item));
      if (key !== undefined) rowOf(key).classList.add('hint');
    }
  }

  // A new position: the rows above the open and the selected part expand,
  // and the row of the selected part (else the open part, else the
  // repository) scrolls into the aside.
  function show(next) {
    const moved = next.open !== state.open || next.sel !== state.sel;
    state = next;
    if (moved) {
      for (const name of [state.open, state.sel]) if (name !== null) above(name).forEach((key) => expanded.add(key));
      if (!tree.contains(document.activeElement)) focusKey = null;
    }
    render();
    if (moved) rowOf([state.sel, state.open, ''].find((key) => key !== null && rowOf(key))).scrollIntoView({ block: 'nearest' });
  }

  function toggle(key) {
    if (!expanded.delete(key)) expanded.add(key);
    focusKey = key;
    render();
  }
  const act = (key) => {
    focusKey = key;
    world.show(key === '' ? null : key);
  };
  const focusRow = (node) => {
    if (!node) return;
    for (const other of rows()) other.tabIndex = -1;
    node.tabIndex = 0;
    focusKey = node.dataset.key;
    node.focus();
  };

  tree.addEventListener('click', (event) => {
    const node = event.target.closest('.row');
    if (node && event.target.closest('.chev:not(.none)')) toggle(node.dataset.key);
    else if (node) act(node.dataset.key);
  });
  tree.addEventListener('dblclick', (event) => {
    const node = event.target.closest('.row');
    if (node && !event.target.closest('.chev') && world.canOpen(node.dataset.key)) world.open(node.dataset.key, false);
  });
  tree.addEventListener('keydown', (event) => {
    const node = event.target.closest('.row');
    if (!node || event.ctrlKey || event.metaKey || event.altKey) return;
    const all = rows();
    const at = all.indexOf(node);
    const key = node.dataset.key;
    const open = expanded.has(key) && node.hasAttribute('aria-expanded');
    const action = {
      ArrowDown: () => focusRow(all[at + 1]),
      ArrowUp: () => focusRow(all[at - 1]),
      Home: () => focusRow(all[0]),
      End: () => focusRow(all[all.length - 1]),
      ArrowRight: () => (open ? focusRow(all[at + 1]) : node.hasAttribute('aria-expanded') && toggle(key)),
      ArrowLeft: () => (open && key !== '' ? toggle(key) : key !== '' && focusRow(rowOf(above(key).pop()))),
      Enter: () => (world.canOpen(key) ? world.open(key, true) : act(key)),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
  });
  const pointer = (on) => (event) => {
    const node = event.target.closest('.row');
    if (node && node.dataset.key && !(event.relatedTarget && node.contains(event.relatedTarget))) world.light(node.dataset.key, on);
  };
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    tree.addEventListener(type, pointer(on));
  }
  return { show, markFromMap };
}
