// The page: the position, the actions that change it, and the start
// (12f). Each change goes through `go`, which draws each area.

function startMap(data) {
  const models = treeModels(data);
  nameFrames(data, models.plain);
  // The folders are parts of the page with the role `folder` (20a); the
  // tree keeps the parts of the map data (12d).
  const held = new Map(data.folders.flatMap((folder) => folder.items.map((item) => [item, folder.name])));
  for (const level of data.levels) {
    for (const place of level.open?.startsWith('dir:') ? level.places.boxes : []) {
      if (place.removed && place.band === 'code' && !held.has(place.part)) held.set(place.part, level.open);
    }
  }
  const lift = (part) => [part.name, held.has(part.name) ? { ...part, parent: held.get(part.name) } : part];
  const folders = data.folders.map((folder) => folderPart(folder.name, folder.label, folder.holder, folder.path, { folder }));
  const quiet = new Map(quietParts(data.levels, models.plain));
  const parts = new Map([...data.now.parts.map(lift), ...quiet, ...folders]);
  const change = readChange(data);
  const removed = new Map((change ? change.removedParts : []).map(lift));
  const counts = new Map(data.change ? data.change.folders.map((item) => [item.folder, item]) : []);
  const drawn = new Map([...parts, ...removed]);
  const pictures = makePictures(data.levels);
  const levels = { has: pictures.has, get: (open) => pictures.of(open, state.view, state.sel) };
  const [stage, svg, legend, note] = ['stage', 'map', 'legend', 'note'].map(byId);
  const legendButton = makeLegendButton(legend, () => showLegendFor());
  const camera = makeCamera(stage, svg, byId('percent'), () => card.room());
  const card = makeCard(stage, ['map', 'facts', 'size', 'legend'].map(byId), cardSized);
  const links = readLinks(data);
  const state = { view: 'structure', open: data.homeOpen, sel: null, commit: null, follow: null };
  const inChange = () => state.view === 'change';
  const address = (more) => canonical({ ...state, follow: state.follow === null ? null : world.reach.routes[state.follow].item.label, ...more }, data.homeOpen);
  let impact = null;
  // `list`: the button `Parts`.
  let [list, hovered, pendingFit, notices] = [null, null, false, []];
  // The box that the last click opened: Escape goes back to it (D243).
  let clicked = null;

  const levelOf = (open) => levels.get(open);
  // A removed part shows at the box of its highest removed ancestor (12f).
  function removedPlace(name) {
    let part = removed.get(name);
    while (removed.has(part.parent)) part = removed.get(part.parent);
    return { open: levelOf(part.parent) ? part.parent : null, box: part.name };
  }
  const map = {
    homeOpen: data.homeOpen,
    hasCommits: data.served,
    isPart: (name) => parts.has(name),
    isRemoved: (name) => removed.has(name),
    hasLevel: (name) => levels.has(name),
    levelOf: (name) => parts.get(name).parent,
    // The route with this label, first in the App `open` (35a).
    routeOf(label, open) {
      const found = world.reach.routes.filter(({ item, number }) => item.label === label && world.ways.routes.has(number))
        .map(({ number }) => ({ follow: number, open: appOf(number) }));
      return found.find((item) => item.open === open) || found[0];
    },
    removedPlace,
    inFolder: (open, name) => {
      if (!held.has(name)) return false;
      for (let up = drawn.get(name).parent; up !== null; up = parts.get(up).parent) if (up === open) return true;
      return open === null;
    },
    onLevel: (open, name, view) => Boolean(levelOf(open)) && (name === open
      || quietPlaces(levelOf(open).places, models.plain).some((place) => place.part === name)
      || pictures.of(open, view).places.boxes.some((place) => place.part === name && (view === 'change' || !place.changeOnly))),
  };

  function showLegendFor() {
    if (!legend.hidden) showLegend(legend, data, state.view, levelOf(state.open).places, state.follow !== null);
  }

  const treeMark = (name) => markInTree(name, state.view, change, removed, impact);

  const focusBox = (name) => boxesOf(svg, name).slice(0, 1).forEach((box) => box.focus());
  const select = (name) => go({ ...state, sel: name });
  const through = (name) => onlyFolder(name, levels, parts, inChange());
  // A click on a box goes through each folder that is the only content
  // (D243); a step of the path opens `exact`ly that part.
  function openLevel(name, keyboard, exact) {
    if (!levelOf(name)) return;
    let open = name;
    while (!exact && through(open) !== null) open = through(open);
    go({ ...state, open, sel: null }, { clicked: name });
    if (keyboard) focusBox(open);
  }
  // Escape goes back to the clicked box, else to the highest box that a
  // click goes through to the open part.
  function boxAbove() {
    if (clicked !== null) return clicked;
    let box = state.open;
    const parent = () => (parts.get(box) || { parent: null }).parent;
    while (parent() !== null && parent() !== data.homeOpen && through(parent()) === box) box = parent();
    return box;
  }
  // The level of a part, with the part selected (12d).
  function showPart(name) {
    const { places } = levelOf(state.open);
    const shown = [...places.boxes, ...quietPlaces(places, models.plain)];
    // An item of a picture with frames, or a quiet box, is selected there.
    if (name === state.open || shown.some((place) => place.part === name && !place.changeOnly && (place.look || !place.band))) select(name);
    else if (removed.has(name)) go({ ...state, open: removedPlace(name).open, sel: removedPlace(name).box });
    else go({ ...state, open: parts.get(name).parent, sel: name });
  }
  // The picture that shows an address: the one of its App.
  const appOf = (number) => pictureOfAddress(world.reach.routes[number], parts, levels) || data.homeOpen;
  // The rest of the helpers, in the picture.
  function showAll(folder) {
    pictures.showAll(state.open);
    drawMap(false);
    go({ ...state }, { replace: true });
    fit();
    focusBox(folder);
  }
  const levelOne = () => go({ ...state, open: null, sel: null });

  const reach = once(() => readReach(data, parts, models.change));
  const world = {
    get view() { return state.view; },
    get commit() { return state.commit; },
    nodes: models.plain.nodes,
    parts, removed, levels, change, links, relations: data.now.relations, compared: data.compared,
    ages: new Map(data.ages.map((age) => [age.part, age])),
    get reach() { return reach(); },
    ways: readWays(data),
    limits: limitsOf(data.now.notLookedFor, models.plain, parts),
    leftOut: (data.now.leftOut || []).reduce((all, item) => all.set(item.app, [...(all.get(item.app) || []), item]), new Map()),
    // A related part in the card: its box in the view, else the part (12e).
    go: (name) => (boxesOf(svg, name).length > 0 ? select(name) : showPart(name)),
    open: openLevel,
    show: showPart,
    close: () => select(null),
    follow: (number, keyboard) => go({ ...(inChange() && state.commit ? state : { view: 'structure' }), open: appOf(number), sel: null }, { follow: number, keyboard }),
  };
  // The new description of a part after a Save (29c), also on its box.
  function describe(name, description) {
    keepDescription(data, parts.get(name), description);
    drawMap(false);
    showSelection(svg, state.sel, state.view !== 'impact');
  }
  // Only the local server gives the edit of a description (29c, D526).
  const editor = globalThis.{{NAME}}Editor;
  world.edit = editor && data.served
    ? editor({ element, describe }, data, () => go({ ...state }, { replace: true })) : (part, texts) => texts;
  // And the text of a file (`read.js`, 34a).
  world.read = data.served ? globalThis.{{NAME}}Reader?.({ element, paths: models.plain.paths }) : null;
  // And the reasons of the changes (`why.js`).
  const why = data.served ? globalThis.{{NAME}}Why?.({ element, append, actionButton, section, plural, moreRows, holdsPath, routeNumbers, svgElement, arrowHead, markBox, clearMarks, markRows, paintReach, checkSection, nearestApp, isFollowed, NO_ADDRESSES, docText, svg, world, paths: models.plain.paths,
    move: (next, how) => go({ ...state, ...next }, how) }) : null;
  const tree = makeTree(byId('aside'), {
    models, home: data.homeOpen, read: world.read, removed, open: openLevel, markOf: treeMark,
    isBox: (key) => quiet.has(key) || (levels.has(key) && key.startsWith('dir:')),
    show: (name) => (name === null ? levelOne() : showPart(name)),
    canOpen: (name) => name !== '' && insideOf(levelOf(name), inChange()) > 0,
    light: (name, on) => {
      lightPart(svg, name, on, impact);
      hovered = on ? name : null;
    },
  });
  const pathActions = { go: (name, keyboard) => (name === null ? levelOne() : openLevel(name, keyboard, true)), keep: () => select(null) };

  function drawMap(entering) {
    const level = levelOf(state.open);
    const focused = document.activeElement?.closest?.('.box');
    const texts = level.places.path.map((item) => pathLabel(item, drawn, data.repository));
    drawLevel(svg, { level, model: models.plain, parts: drawn, levels, relations: data.now.relations, view: state.view, counts, texts, open: openLevel, go: pathActions.go,
      routes: world.ways.limits.has(state.open) && (() => select(state.open)),
      unfold: (name) => (pictures.opensAll(state.open, name) ? showAll(name) : tree.unfold(name)) }, entering);
    document.title = `{{NAME}} — ${texts.join(' › ')}`;
    // A part that does not show is not selected (12f), but a helper is (33c).
    const hidden = level.places.flow && drawn.get(state.sel)?.parent === state.open;
    if (state.sel !== null && !hidden && boxesOf(svg, state.sel).length === 0) state.sel = null;
    const isOne = inChange() && (state.follow !== null || why?.paint());
    if (inChange() && !isOne) {
      const marks = changeMarks(change, level, parts, levels);
      for (const { part } of quietPlaces(level.places, models.plain)) marks.boxes.set(part, quietMark(models.plain.nodes.get(part), models.plain.nodes));
      paintChange(svg, marks, frameOf(level.places, true));
      markRows(svg, world.reach);
    }
    if (!isOne) paintReach(svg, world, null);
    drawFacts();
    showLegendFor();
    const picture = pictureOf(placesOf(level, inChange()), inChange());
    camera.setPicture(...bareHome(svg, level.places, picture));
    if (focused) focusBox(focused.dataset.part);
  }

  function drawFacts() {
    showFacts(byId('facts'), levelOf(state.open), [legendButton], data.now.notRead || [], parts);
  }

  // The selected box shows left of the small card (12b, "Showing a box").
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

  // Each change of the position. `how`: { notices, replace (the same entry
  // of the history), redraw (the same position again), first (the start), follow (the number of an address:
  // each other change leaves it, 35a), keyboard }.
  function go(next, how = {}) {
    const follow = how.follow ?? (how.redraw ? state.follow : null);
    const commit = next.commit ?? null;
    let other = how.redraw || follow !== state.follow || commit !== state.commit;
    const level = next.open !== state.open || how.first;
    const view = next.view !== state.view;
    const chosen = next.sel !== state.sel;
    const drawnPlaces = level ? null : levelOf(state.open).places;
    const before = level || view ? motionBefore(svg) : null;
    Object.assign(state, next, { commit, follow });
    other ||= !level && !view && levelOf(state.open).places !== drawnPlaces;
    if (level) clicked = how.clicked || null;
    world.read?.(null);
    if (level || view || other) drawMap(level && !how.first);
    showTabs(state.view);
    // The list of the changes is in the place of the card.
    const reasons = follow === null && inChange() && why?.ready();
    camera.setBeside(reasons);
    if (follow === null) {
      list.hold(reasons);
      camera.setWay(null);
    }
    impact = state.view === 'impact' && state.sel !== null ? impactMarks(levelOf(state.open), state.sel) : null;
    if (state.view === 'impact') {
      paintImpact(svg, impact);
      paintReach(svg, world, drawn.get(state.sel));
    }
    showSelection(svg, state.sel, state.view !== 'impact');
    lightPart(svg, hovered, hovered !== null, impact);
    notices = (how.redraw ? notices : []).concat(how.notices || []);
    showNote(note, data, change, state, notices, impact, state.sel === null ? '' : drawn.get(state.sel).label, impact && drawn.get(state.sel)?.quiet && routeCount(models.plain.nodes.get(state.sel), world));
    tree.show({ ...state });
    showPath(byId('path'), data, parts, state.open, pathActions, level && !how.first);
    if (follow !== null) showWay(how.keyboard);
    else if (reasons && state.sel === null) why.show(card);
    else card.show(state.sel === null ? null : drawn.get(state.sel), removed.has(state.sel), boxesOf(svg, state.sel)[0], world);
    if (level && !how.first) byId('live').textContent = levelWords(data, parts, levelOf(state.open), state.open);
    // At the automatic fit, a new view and a card that opens or closes fit
    // again (12b, "The fit"; D171, D326).
    if (level || other || (view && camera.isAutomatic()) || camera.roomChanged()) fit();
    else if (chosen) showSelectedBox();
    writeAddress(address(), !how.replace && (level || view || other));
    if (view && !level) motionAfter(svg, before);
  }

  // The picture and the card of an address (35a): the list closes.
  function showWay(keyboard) {
    const way = wayOf(state.follow, world);
    const title = routeTitle(state.follow, world);
    const nodes = paintWay(svg, way, title, placesOf(levelOf(state.open), false), world);
    list.hold(true);
    camera.setWay({ nodes, list: list.held(), height: card.height });
    card.showWay(way, title, world, keyboard);
    why?.follow(state.follow, way);
    byId('live').textContent = `Follows ${title}: ${plural(way.steps.length, 'step')}`;
  }

  // The start, Back, Forward and a new text after `#`: the position of the
  // address, else `start` (12f, "Home and the start").
  function readAddress(first) {
    const text = addressText();
    // The second event of one move, after the page wrote the address.
    if (!first && text === address()) return;
    // A shared page starts at the position of the address only (12f).
    const start = data.mode === 'shared' ? '' : data.start;
    const { position, notices } = resolvePosition(readText(text === null ? start : text), map);
    go({ view: position.view, open: position.open, sel: position.sel, commit: position.commit }, { notices, replace: true, first, follow: position.follow });
  }

  // Escape: the first step that applies (12f, "The keys").
  function escape() {
    if (!legend.hidden) legendButton.click();
    else if (card.isLarge()) card.makeSmall();
    else if (state.sel !== null || state.follow !== null) select(null);
    else if (inChange() && state.commit !== null) why.choose(null);
    else if (state.open !== null) {
      const before = boxAbove();
      const parent = parts.get(before) ? parts.get(before).parent : null;
      go({ ...state, open: levelOf(parent) ? parent : null, sel: null });
      focusBox(before);
    } else if (camera.isActive()) camera.release();
  }

  const toggle = (box) => select(state.sel === box.dataset.part ? null : box.dataset.part);
  // A double click opens the box of its first click, also when the fit moved it (D326).
  let first = null;
  svg.addEventListener('click', (event) => {
    const box = event.target.closest('.box');
    if (event.detail === 2 && first) return openLevel(first);
    if ((first = box?.dataset.part)) toggle(box);
  });
  svg.addEventListener('keydown', (event) => {
    const box = event.target.closest('.box');
    if (box && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      toggle(box);
    }
  });
  const light = (on) => (event) => {
    const box = event.target.closest?.('.box');
    if (box && !(event.relatedTarget && box.contains(event.relatedTarget))) {
      lightPart(svg, box.dataset.part, on, impact);
      tree.markFromMap(box.dataset.part, on);
      hovered = on ? box.dataset.part : null;
      if (on && event.type === 'focusin' && box.matches(':focus-visible')) revealBox(stage, box, camera, card.room());
    }
  };
  onHover(svg, light);
  followDrag(svg, camera, () => select(null));
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !event.defaultPrevented) escape();
  });
  byId('home').addEventListener('click', (event) => {
    event.preventDefault();
    go({ view: 'structure', open: data.homeOpen, sel: null });
  });
  for (const [id, act] of Object.entries({ smaller: () => camera.scaleAtCentre(0.8), larger: () => camera.scaleAtCentre(1.25), fit })) byId(id).addEventListener('click', act);
  // A new window size fits again only at the automatic fit (D171).
  window.addEventListener('resize', () => {
    if (camera.isAutomatic() || pendingFit) fit();
  });
  new ResizeObserver(() => camera.follow()).observe(stage);
  window.addEventListener('popstate', () => readAddress(false));
  window.addEventListener('hashchange', () => readAddress(false));

  startTabs((view) => go({ ...state, view }));
  list = startPartsButton(byId('parts'), byId('main'), byId('aside'), fit);
  // sendshare.js, which a local server sends, or copy.js (D335).
  (data.served ? globalThis.{{NAME}}Share({ element, actionButton, keep, dataText }) : startShare)(byId('share'), byId('tip'), () => address({ commit: null }), data.mode);
  svg.hidden = false;
  byId('size').hidden = false;
  readAddress(true);
}

startGround();
// `start.js` in a page of the tool, `shared.js` in the view of the share
// service (D335).
startPage();
