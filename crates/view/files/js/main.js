// The page: the position, the actions that change it, and the start
// (12f). Each change goes through `go`, which draws each area.

// The switch of the ground (12g): `data-ground`, kept when the browser can.
function startGround() {
  const root = document.documentElement;
  const buttons = [...document.querySelectorAll('#ground button')];
  const show = () => buttons.forEach((button) => button.setAttribute('aria-pressed', String(button.dataset.ground === root.dataset.ground)));
  for (const button of buttons) {
    button.addEventListener('click', () => {
      root.dataset.ground = button.dataset.ground;
      try {
        localStorage.setItem('{{NAME}}.ground', button.dataset.ground);
      } catch (error) {
        // A private window: the choice is not kept.
      }
      show();
    });
  }
  show();
}

function startMap(data) {
  const byId = (id) => document.getElementById(id);
  // An App in the root folder has the label `.`: the map data never holds
  // the name of the repository (02a), so the page shows it (D427).
  for (const part of data.now.parts) if (part.role === 'app' && part.label === '.') part.label = data.repository;
  // The folders as parts of the page (20a), with the role `folder`; the
  // tree keeps the parts of the map data (12d).
  const held = new Map(data.folders.flatMap((folder) => folder.items.map((item) => [item, folder.name])));
  for (const level of data.levels) {
    for (const place of level.open && level.open.startsWith('dir:') ? level.places.boxes : []) {
      if (place.removed && place.band === 'code' && !held.has(place.part)) held.set(place.part, level.open);
    }
  }
  const lift = (part) => [part.name, held.has(part.name) ? { ...part, parent: held.get(part.name) } : part];
  const folders = data.folders.map((folder) => [folder.name, {
    name: folder.name, role: 'folder', word: 'folder', label: folder.label, parent: folder.holder, folder,
    outputs: [], tags: [], entryPoints: [], pages: [], code: { path: folder.path, line: null },
  }]);
  const parts = new Map([...data.now.parts.map(lift), ...folders]);
  const change = readChange(data);
  const removed = new Map((change ? change.removedParts : []).map(lift));
  const counts = new Map(data.change ? data.change.folders.map((item) => [item.folder, item]) : []);
  const drawn = new Map([...parts, ...removed]);
  const levels = new Map(data.levels.map((level) => [level.open === null ? '' : level.open, level]));
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'facts', 'size', 'legend'].map(byId), cardSized);
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null };
  let impact = null;
  let pendingFit = false;
  let hovered = null;
  // The box that the last click opened: Escape goes back to it (D243).
  let clicked = null;

  const levelOf = (open) => levels.get(open === null ? '' : open);
  // The level of now of a removed part, and its highest removed ancestor, whose box is there (12f).
  function removedPlace(name) {
    let part = removed.get(name);
    while (removed.has(part.parent)) part = removed.get(part.parent);
    return { open: levelOf(part.parent) ? part.parent : null, box: part.name };
  }
  const map = {
    homeOpen: data.homeOpen,
    isPart: (name) => parts.has(name),
    isRemoved: (name) => removed.has(name),
    hasLevel: (name) => levels.has(name),
    levelOf: (name) => parts.get(name).parent,
    removedPlace,
    inFolder: (open, name) => {
      if (!held.has(name)) return false;
      for (let up = drawn.get(name).parent; up !== null; up = parts.get(up).parent) if (up === open) return true;
      return open === null;
    },
    onLevel: (open, name, view) => Boolean(levelOf(open)) && (name === open
      || levelOf(open).places.boxes.some((place) => place.part === name && (view === 'change' || !place.changeOnly))),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, levelOf(state.open).places);
  }

  // The mark of a row of the tree (12c, "The marks in the tree").
  function treeMark(name) {
    const item = state.view === 'change' && change ? change.part(name) : null;
    const kind = item && item.change ? item.change : (state.view === 'change' && removed.has(name) ? 'removed' : null);
    if (CHANGE_MARKS[kind] && kind !== 'may-be-affected') {
      return { ...CHANGE_MARKS[kind], sign: CHANGE_MARKS[kind].word[0], light: false };
    }
    if (item && item.changedInside) return { cls: 'm-changed', word: CHANGED_INSIDE, sign: '~', light: true };
    const mark = state.view === 'impact' && impact ? impact.boxes.get(name) : null;
    return mark && { cls: mark.uses ? 'i-uses' : 'i-usedby', word: impactWord(mark), sign: mark.uses ? '▼' : '▲', light: !mark.direct };
  }

  const focusBox = (name) => boxesOf(svg, name).slice(0, 1).forEach((box) => box.focus());
  const select = (name) => go({ ...state, sel: name });
  const through = (name) => onlyFolder(name, levels, parts, state.view === 'change');
  // Opens a part. A click on a box goes through each folder that is the
  // only content (D243); a step of the path shows `exact`ly that part.
  function openLevel(name, keyboard, exact) {
    if (!levelOf(name)) return;
    let open = name;
    while (!exact && through(open) !== null) open = through(open);
    go({ ...state, open, sel: null }, { clicked: name });
    if (keyboard) focusBox(open);
  }
  // The box that Escape goes back to: the one that the person clicked,
  // else the highest one that a click goes through to the open part.
  function boxAbove() {
    if (clicked !== null) return clicked;
    let box = state.open;
    const parent = () => (parts.get(box) || { parent: null }).parent;
    while (parent() !== null && parent() !== data.homeOpen && through(parent()) === box) box = parent();
    return box;
  }
  // Shows a part: the level that it is on, with the part selected (12d).
  function showPart(name) {
    if (name === state.open) select(name);
    else if (removed.has(name)) go({ ...state, open: removedPlace(name).open, sel: removedPlace(name).box });
    else go({ ...state, open: parts.get(name).parent, sel: name });
  }
  const levelOne = () => go({ ...state, open: null, sel: null });

  const world = {
    get view() { return state.view; },
    parts, removed, levels, change, links, relations: data.now.relations, compared: data.compared,
    ages: new Map(data.ages.map((age) => [age.part, age])),
    limits: limitsOf(data.now.notLookedFor, parts),
    leftOut: (data.now.leftOut || []).reduce((all, item) => all.set(item.app, [...(all.get(item.app) || []), item]), new Map()),
    // A related part in the card: its box in the view, else the part (12e).
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
    // True after a template is chosen (23a).
    get templated() { return Boolean(data.descriptions && data.descriptions.template); },
  };
  // The template view comes from the local server, next to the page
  // (`template.js`, 23b, D391); a page with no server has none (D392).
  const served = globalThis.{{NAME}}Templates;
  const templates = world.template = served && data.served
    ? served({ element, levelText }, data, stage, showPart, () => {
      drawFacts();
      go({ ...state }, { replace: true });
    })
    : { bar: () => null, button: () => null, preview: () => null };
  document.documentElement.classList.toggle('templated', Boolean(data.descriptions && data.descriptions.template));
  const plain = (all) => new Map(all.map((part) => [part.name, part]));
  const tree = makeTree(byId('aside'), {
    repository: data.repository, parts: plain(data.now.parts), removed: plain(change ? change.removedParts : []), open: openLevel, markOf: treeMark,
    isBox: (key) => levels.has(key) && key.startsWith('dir:'),
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), state.view === 'change') > 0,
    light: (name, on) => {
      lightPart(svg, name, on);
      hovered = on ? name : null;
    },
  });
  const pathActions = { go: (name, keyboard) => (name === null ? levelOne() : openLevel(name, keyboard, true)), keep: () => select(null) };

  function drawMap(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement && document.activeElement.closest ? document.activeElement.closest('.box') : null;
    const texts = level.places.path.map((item) => pathLabel(item, drawn, data.repository));
    drawLevel(svg, { level, parts: drawn, levels, relations: data.now.relations, view: state.view, counts, texts, open: openLevel, go: pathActions.go }, entering);
    document.title = `{{NAME}} — ${texts.join(' › ')}`;
    // A part that the view does not show is not selected (12f).
    if (state.sel !== null && boxesOf(svg, state.sel).length === 0) state.sel = null;
    if (state.view === 'change') paintChange(svg, changeMarks(change, level, parts, levels), frameOf(level.places, true));
    drawFacts();
    showLegendFor();
    const picture = pictureOf(placesOf(level, state.view === 'change'), state.view === 'change');
    camera.setPicture(picture.width, picture.height);
    if (focused) focusBox(focused.dataset.part);
    if (hovered !== null) lightPart(svg, hovered, true);
  }

  // The line of facts of the open level, with the button of the template.
  function drawFacts() {
    showFacts(byId('facts'), levelOf(state.open), [templates.bar(), legendButton], data.now.notRead || []);
  }

  // The move that shows the selected box left of the small card (12b, "Showing a box").
  function showSelectedBox() {
    const box = state.sel === null || card.isLarge() ? null : boxesOf(svg, state.sel)[0];
    if (box) revealBox(stage, box, camera, card.room());
  }
  // The fit waits while the card is large (12b, 12e).
  function fit() {
    pendingFit = card.isLarge();
    if (pendingFit) return;
    camera.fit(showSelectedBox);
  }
  function cardSized(large) {
    if (large && !legend.hidden) legendButton.click();
    else if (!large && pendingFit) fit();
    else if (!large) showSelectedBox();
  }

  // Each change of the position; `how` is { notices, replace (the same
  // entry of the history), first (the start) }.
  function go(next, how = {}) {
    const level = next.open !== state.open || how.first;
    const view = next.view !== state.view;
    const chosen = next.sel !== state.sel;
    const before = level || view ? motionBefore(svg) : null;
    Object.assign(state, next);
    if (level) clicked = how.clicked || null;
    if (level || view) drawMap(level && !how.first);
    showTabs(state.view);
    impact = state.view === 'impact' && state.sel !== null ? impactMarks(levelOf(state.open), state.sel) : null;
    if (state.view === 'impact') paintImpact(svg, impact);
    showSelection(svg, state.sel, state.view !== 'impact');
    showNote(note, data, change, state, how.notices || [], impact, state.sel === null ? '' : drawn.get(state.sel).label);
    tree.show({ ...state });
    showPath(byId('path'), data, parts, state.open, pathActions, level && !how.first);
    card.show(state.sel === null ? null : drawn.get(state.sel), removed.has(state.sel), boxesOf(svg, state.sel)[0], world);
    if (level && !how.first) byId('live').textContent = levelWords(data, parts, levelOf(state.open), state.open);
    // A new view, and a card that opens or closes, fit again while the
    // picture is at its automatic fit (12b, "The fit"; D171, D326).
    if (level || (view && camera.isAutomatic()) || camera.roomChanged()) fit();
    else if (chosen) showSelectedBox();
    writeAddress(canonical(state, data.homeOpen), !how.replace && (level || view));
    if (view && !level) motionAfter(svg, before);
  }

  // The start, Back and Forward, and a new text after `#`: the position of
  // the address, else `start` (12f, "Home and the start").
  function readAddress(first) {
    const text = addressText();
    // The second event of one move, after the page wrote the address.
    if (!first && text === canonical(state, data.homeOpen)) return;
    // A shared page starts at the position of the address only (12f).
    const start = data.mode === 'shared' ? '' : data.start;
    const { position, notices } = resolvePosition(readText(text === null ? start : text), map);
    go(position, { notices, replace: true, first });
  }

  // Escape: the first step that applies (12f, "The keys").
  function escape() {
    if (!legend.hidden) legendButton.click();
    else if (card.isLarge()) card.makeSmall();
    else if (state.sel !== null) select(null);
    else if (state.open !== null) {
      const before = boxAbove();
      const parent = parts.get(before) ? parts.get(before).parent : null;
      go({ ...state, open: levelOf(parent) && parent !== null ? parent : null, sel: null });
      focusBox(before);
    } else if (camera.isActive()) camera.release();
  }

  const toggle = (box) => select(state.sel === box.dataset.part ? null : box.dataset.part);
  let first = null; // A double click opens the box of its first click, also when the fit moved it (D326).
  svg.addEventListener('click', (event) => {
    const box = event.target.closest('.box');
    if (event.detail === 2 && first) return openLevel(first);
    if ((first = box && box.dataset.part)) toggle(box);
  });
  svg.addEventListener('keydown', (event) => {
    const box = event.target.closest('.box');
    if (box && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggle(box);
    }
  });
  const light = (on) => (event) => {
    const box = event.target.closest && event.target.closest('.box');
    if (box && !(event.relatedTarget && box.contains(event.relatedTarget))) {
      lightPart(svg, box.dataset.part, on);
      tree.markFromMap(box.dataset.part, on);
      hovered = on ? box.dataset.part : null;
      if (on && event.type === 'focusin' && box.matches(':focus-visible')) revealBox(stage, box, camera, card.room());
    }
  };
  for (const [type, on] of [['mouseover', true], ['mouseout', false], ['focusin', true], ['focusout', false]]) {
    svg.addEventListener(type, light(on));
  }
  followDrag(svg, camera, () => select(null));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !event.defaultPrevented) escape();
  });
  byId('home').addEventListener('click', (event) => {
    event.preventDefault();
    go({ view: 'structure', open: data.homeOpen, sel: null });
  });
  byId('smaller').addEventListener('click', () => camera.scaleAtCentre(0.8));
  byId('larger').addEventListener('click', () => camera.scaleAtCentre(1.25));
  byId('fit').addEventListener('click', fit);
  // A new window size fits again at the automatic fit; else the scale and the place stay (D171).
  window.addEventListener('resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  window.addEventListener('popstate', () => readAddress(false));
  window.addEventListener('hashchange', () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  // A local page shares to its service (`sendshare.js`); the other pages
  // copy the link (`copy.js`). Each page holds one of the two (D335).
  startShare(byId('share'), byId('tip'), () => canonical(state, data.homeOpen), data.mode);
  svg.hidden = false;
  byId('size').hidden = false;
  readAddress(true);
  if (templates.open && /[?&]template/.test(location.search)) templates.open(null);
}

startGround();
// The start of a page of the tool (`start.js`) or of the view of the
// share service (`shared.js`): each page holds one of the two (D335).
startPage();
