// The list "Parts" in the aside (12d): its rows, clicks and keys.

// The marks of a file and a folder with no box in the change view.
const SIGN_MARKS = { '+': 'new', '?': 'new', '~': 'changed', '-': 'removed' };

// The quiet mark of a closed folder row with a marked part inside (12c).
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

// `world` gives the parts and the actions (isBox: a folder box, 20b).
const makeTree = (function (aside, world) {
  const tree = element('div', 'tree', null, { role: 'tree', 'aria-label': 'Parts of the repository' });
  const say = element('p', 'tree-say', null, { role: 'status' });
  aside.replaceChildren(element('div', 'aside-label', 'Parts'), tree, say);
  // Only the change view has removed rows (12d).
  const { models } = world;
  const expanded = new Set(models.plain.opened);
  // Its own rows that are open at the start, one time.
  const openChange = once(() => models.change.opened.filter((key) => !models.plain.opened.includes(key)).forEach((key) => expanded.add(key)) || true);
  let state = { view: 'structure', open: null, sel: null };
  let focusKey = null;
  let lit = null;

  const model = () => (state.view === 'change' ? models.change : models.plain);
  const nodeOf = (key) => model().nodes.get(key);
  // The row of the repository holds the part of the root folder that has
  // no row; one row can have more than one key.
  const keyOf = (name) => (nodeOf(name) || (nodeOf('').carries === name ? nodeOf('') : { key: null })).key;
  const rowOf = (key) => (key === null ? null : pick(tree, `[data-key="${CSS.escape(key)}"]`));
  const rows = () => nodes(tree, '.row');
  // From the repository down.
  const above = (name) => {
    const keys = [];
    const start = nodeOf(keyOf(name));
    for (let node = start && start.parent !== null ? nodeOf(start.parent) : null; node; node = node.parent === null ? null : nodeOf(node.parent)) keys.unshift(node.key);
    return keys;
  };
  // The part or the folder box of a row, or null (20b): of the name under
  // the pointer in a row with more than one part (D753).
  const target = (node, event) => {
    const name = event?.target.closest('[data-step]');
    if (name) return name.dataset.step;
    return node.part ? node.part.name : node.keys.findLast(world.isBox) || null;
  };
  const ownMark = (node) => {
    if (node.part || node.carries) return node.keys.map((key) => world.markOf(key || node.carries)).findLast(Boolean);
    const mark = state.view === 'change' && CHANGE_MARKS[SIGN_MARKS[node.sign]];
    return mark ? { ...mark, sign: mark.word[0] } : null;
  };
  const marksBelow = (node) => node.children.map(nodeOf).flatMap((child) => [ownMark(child) || [], marksBelow(child)].flat());
  const isOpen = (node) => node.keys.includes(state.open) || (node.key === '' && [world.top, node.carries].includes(state.open));

  const markNode = (mark) => mark && element('span', `tmark ${mark.cls}${mark.light ? ' light' : ''}`, mark.sign, { title: mark.word });

  function row(node, depth) {
    const { key } = node;
    const has = node.children.length > 0;
    const open = expanded.has(key);
    const selected = state.sel !== null && node.keys.includes(state.sel);
    const top = key === '' || key === OUTSIDE;
    const item = element('div', 'row', null, {
      'data-key': key, role: 'treeitem', 'aria-level': depth + 1, tabindex: -1, 'aria-selected': selected, ...(has && { 'aria-expanded': open }),
    });
    item.style.paddingLeft = `${8 + 13 * depth}px`;
    for (const [name, on] of Object.entries({
      open: isOpen(node), selected, repository: key === '', outside: key === OUTSIDE, bare: node.bare && !top,
      file: !node.folder && !node.part, removed: node.sign === '-' || (node.part && world.removed.has(node.part.name)),
    })) item.classList.toggle(name, Boolean(on));
    if (node.keys.includes(state.open)) put(item, 'aria-current', 'location');
    const names = node.steps.map((step) => {
      const [, name, slash] = /^(.*?)(\/?)$/s.exec(step.name);
      const part = node.steps.length > 1 && step.part;
      return element('span', null, [name, slash && element('span', 'slash', slash)], part && { 'data-step': part.name, title: step.title });
    });
    // With no server, a file with no card is a link (34a).
    const href = !world.read && key[0] === '/' && !/[-?]/.test(node.sign) && codeHref(world.links, { path: key.slice(1), line: null });
    append(item, [
      key === '' ? element('span', 'repo-icon', null, UNSAID)
        : element('span', `chev${has ? '' : ' none'}${open ? ' turned' : ''}`, has ? '›' : null, UNSAID),
      // A part that is no folder and no file has the shape of its box.
      !top && (node.alone ? partIcon(node.part) : pathIcon(node.folder)),
      href ? codeLink(names, { title: node.title, href, tabindex: -1 }, 'name') : element('span', 'name', names, { title: node.title }),
      href && element('span', 'out', '↗', { role: 'img', 'aria-label': 'Opens on GitHub in a new tab' }),
      node.why && element('span', 'why', node.why),
      markNode(ownMark(node) || (has && !open && state.view !== 'structure' && folderMark(state.view, marksBelow(node)))),
    ]);
    return item;
  }

  // The first row that is there: the focus, the selected part, the open one.
  const shownRow = (focus) => [focus, keyOf(state.sel), keyOf(state.open), ''].map(rowOf).find(Boolean);

  function render() {
    const focused = tree.contains(document.activeElement);
    const items = [];
    const walk = (node, depth) => {
      items.push(row(node, depth));
      if (expanded.has(node.key)) for (const child of node.children) walk(nodeOf(child), depth + 1);
    };
    walk(nodeOf(''), 0);
    if (nodeOf(OUTSIDE)) walk(nodeOf(OUTSIDE), 0);
    tree.replaceChildren(...items);
    const first = shownRow(focusKey);
    focusKey = first.dataset.key;
    first.tabIndex = 0;
    if (focused) rowOf(focusKey).focus();
    if (lit !== null) markFromMap(lit, true);
  }

  // A box under the pointer marks its row, or with a dashed line its
  // nearest row that shows (D94).
  function markFromMap(part, on) {
    for (const item of nodes(tree, '.lit, .hint')) item.classList.remove('lit', 'hint');
    lit = on ? part : null;
    if (!on) return;
    if (rowOf(keyOf(part))) rowOf(keyOf(part)).classList.add('lit');
    else {
      const key = above(part).reverse().find((item) => rowOf(item));
      if (key !== undefined) rowOf(key).classList.add('hint');
    }
  }

  // Only the aside scrolls, never the page or a page around a frame, as
  // `scrollIntoView` would (D169).
  function reveal(item) {
    const area = rectOf(aside);
    const box = rectOf(item);
    if (box.top < area.top) aside.scrollTop -= Math.ceil(area.top - box.top);
    else if (box.bottom > area.bottom) aside.scrollTop += Math.ceil(box.bottom - area.bottom);
  }

  // The rows above the open and the selected part expand; the selected
  // row scrolls into the aside.
  function show(next) {
    const moved = next.open !== state.open || next.sel !== state.sel;
    state = next;
    if (state.view === 'change') openChange();
    if (moved) {
      for (const part of [state.open, state.sel]) if (part !== null) above(part).forEach((key) => expanded.add(key));
      if (!tree.contains(document.activeElement)) focusKey = null;
    }
    render();
    // The first picture leaves the list at its top.
    if (moved && (state.sel !== null || state.open !== world.home)) reveal(shownRow(null));
  }

  function toggle(key) {
    if (!expanded.delete(key)) expanded.add(key);
    focusKey = key;
    render();
  }
  // The row of a folder with no picture shows what is in it.
  function unfold(name) {
    const key = keyOf(name);
    if (key === null) return;
    above(name).forEach((item) => expanded.add(item));
    expanded.add(key);
    focusKey = key;
    render();
    focusRow(rowOf(key));
  }
  // A click on a row (12d): its part, else its rows; a file with no part
  // gets the focus, which shows its reason, and
  // the local server gives its text (D755, 34a).
  const act = (key, event) => {
    const node = nodeOf(key);
    const name = target(node, event);
    focusKey = key;
    if (key === '') world.show(null);
    else if (name !== null) {
      // The row of a quiet box opens too (D759).
      if (!node.part && node.children.length > 0 && (canOpen(key) || state.sel !== name || !expanded.delete(key))) expanded.add(key);
      world.show(name);
    }
    else if (node.children.length > 0) toggle(key);
    else {
      focusRow(rowOf(key));
      if (node.folder || node.sign === '-') return;
      const link = pick(rowOf(key), 'a');
      if (world.read) world.read(key.slice(1));
      // A click on the link follows it by itself. The key Enter does not, nor a
      // click on the row when its content was not drawn yet, after a scroll.
      else if (link) link.contains(event?.target) || link.click();
      else say.textContent = 'To read a file, run "{{NAME}} open" on your own computer.';
    }
  };
  const canOpen = (key) => target(nodeOf(key)) !== null && world.canOpen(target(nodeOf(key)));
  const focusRow = (item) => {
    if (!item) return;
    for (const other of rows()) other.tabIndex = -1;
    item.tabIndex = 0;
    focusKey = item.dataset.key;
    item.focus();
  };

  // No `dblclick`: the first click drew the rows again. A double click
  // opens a part with parts inside.
  on(tree, 'click', (event) => {
    const item = event.target.closest('.row');
    if (!item) return;
    const key = item.dataset.key;
    const chevron = event.target.closest('.chev:not(.none)');
    if (event.detail === 2 && !chevron && canOpen(key)) world.open(target(nodeOf(key), event), false);
    if (event.detail > 1 && !chevron && (canOpen(key) || !nodeOf(key).part)) return;
    if (chevron) toggle(key);
    else act(key, event);
  });
  on(tree, 'keydown', (event) => {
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
      End: () => focusRow(all.at(-1)),
      ArrowRight: () => (open ? focusRow(all[at + 1]) : has && toggle(key)),
      ArrowLeft: () => (open && key !== '' ? toggle(key) : parent !== null && focusRow(rowOf(parent))),
      Enter: () => (canOpen(key) ? world.open(target(nodeOf(key)), true) : act(key)),
    }[event.key];
    if (!action) return;
    event.preventDefault();
    action();
  });
  const pointer = (on) => (event) => {
    const item = event.target.closest('.row');
    const name = item && !item.contains(event.relatedTarget) ? target(nodeOf(item.dataset.key)) : null;
    if (name !== null) world.light(name, on);
  };
  onHover(tree, pointer);
  return { show, markFromMap, unfold };
});
