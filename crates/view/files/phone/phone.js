// The layout for a narrow screen (12h): what `phone.css` cannot do. The page
// loads this file by its address only in a window under 1024 px (`narrow.js`).

const one = (selector) => document.querySelector(selector);
const rectOf = (node) => node.getBoundingClientRect();

// The scale of the start, and the width that shows the first box and the
// start of the next one at this scale.
const START = 0.85;
const START_WIDTH = 460;
// A finger that moves less is a tap; a tap takes a target this near to it.
const TAP = 8;
const NEAR = 22;
const TARGETS = '.box:not(.open-folder), .more-row, .crumb';

// The start of a picture that is too large to read on this screen: at the
// word `request`, else at its first box, with the top of its frame. `Fit`
// shows all of it.
function makeStart({ camera: { view }, state }) {
  let last = null;
  let whole = false;
  one('#fit').addEventListener('click', () => { whole = true; }, true);
  return (width, height) => {
    const now = [state.open, view.width, view.height, view.start, width].join();
    const k = Math.min(START, width / START_WIDTH);
    const isKnown = now === last;
    last = now;
    if (whole || Math.min((width - 16) / view.width, height / (view.height - view.start)) >= k) {
      whole = false;
      return false;
    }
    // The same picture: it stays where it is, also when a panel opens.
    if (isKnown) return true;
    const boxOf = (selector) => one(`#map ${selector}`)?.getBBox();
    const word = boxOf('.request:not(.shared) .line-word');
    const frame = boxOf('.frame');
    const first = one('#map .boxes > .box');
    const [, x, y] = /translate\((\S+) (\S+)\)/.exec(first?.getAttribute('transform')) || [0, 0, 0];
    view.k = k;
    view.x = word ? word.x - 8 / k : Math.max(-8 / k, Number(x) + (first?.getBBox().width ?? 0) / 2 - width / 2 / k);
    view.y = Math.max(view.start, (frame?.y ?? 0) - 12 / k);
    // The way in stays on the screen when the frame is high.
    const at = word ? word.y : Number(y);
    if ((at - view.y) * k > height * 0.7) view.y = at - height * 0.4 / k;
    return true;
  };
}

// The target nearest to a tap that hits none (44 px for each finger).
function nearest(svg, { target, clientX, clientY }) {
  if (target.closest(`${TARGETS}, .inside`)) return null;
  const far = (node) => {
    const { left, right, top, bottom } = rectOf(node);
    return Math.hypot(Math.max(left - clientX, 0, clientX - right), Math.max(top - clientY, 0, clientY - bottom));
  };
  const [found] = [...svg.querySelectorAll(TARGETS)].map((node) => [far(node), node]).filter(([length]) => length <= NEAR).sort(([a], [b]) => a - b);
  return found?.[1] ?? null;
}

// The fingers on the map: one moves it, also from a box, and two make it
// larger or smaller around the point between them. The page itself handles
// each other pointer.
function followFingers({ camera }, narrow) {
  const [stage, svg] = ['#stage', '#map'].map(one);
  const fingers = new Map();
  let [from, moved, aim] = [null, false, null];
  const listen = (type, act) => stage.addEventListener(type, (event) => {
    if (narrow.matches && svg.contains(event.target)) act(event);
  }, true);
  listen('pointerdown', (event) => {
    if (fingers.size === 0) [from, moved, aim] = [event, false, null];
    if (event.pointerType !== 'touch') return;
    fingers.set(event.pointerId, event);
    if (fingers.size > 1) moved = true;
  });
  listen('pointermove', (event) => {
    const old = fingers.get(event.pointerId);
    if (!old) return;
    event.stopPropagation();
    if (!moved && Math.hypot(event.clientX - from.clientX, event.clientY - from.clientY) < TAP) return;
    moved = true;
    // The point between the first two fingers and their distance.
    const pair = () => {
      const [a, b = a] = fingers.values();
      return [(a.clientX + b.clientX) / 2, (a.clientY + b.clientY) / 2, Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY)];
    };
    const [oldX, oldY, before] = pair();
    fingers.set(event.pointerId, event);
    const [x, y, after] = pair();
    camera.moveBy(x - oldX, y - oldY);
    const { left, top } = rectOf(stage);
    if (before > 0 && after > 0) camera.scaleAt(after / before, x - left, y - top);
  });
  for (const type of ['pointerup', 'pointercancel']) {
    listen(type, (event) => {
      if (!fingers.delete(event.pointerId)) return;
      if (type === 'pointerup' && !moved) aim = nearest(svg, event);
      if (!moved && !aim) return;
      // Not a tap on the empty map: the page ends its press with no click.
      event.stopPropagation();
      svg.dispatchEvent(new PointerEvent('pointercancel', { pointerId: event.pointerId }));
    });
  }
  listen('click', (event) => {
    if (!event.isTrusted || event.detail === 0 || !(moved || aim)) return;
    event.stopPropagation();
    const { clientX, clientY, detail } = event;
    if (!moved) aim.dispatchEvent(new MouseEvent('click', { bubbles: true, clientX, clientY, detail }));
    [moved, aim] = [false, null];
  });
}

// The list "Parts" over the screen. The page keeps its own choice for a wide
// window, so this one has a class of its own.
function makeList({ state }, narrow) {
  const [button, aside, main] = ['#parts', '#aside', '#stage'].map(one);
  const root = document.documentElement;
  const isOpen = () => root.matches('.list-open');
  const words = button.lastChild.data;
  const say = () => {
    const pressed = narrow.matches ? String(isOpen()) : String(!aside.hidden);
    if (button.getAttribute('aria-pressed') !== pressed) button.setAttribute('aria-pressed', pressed);
    button.lastChild.data = isOpen() ? 'Close' : words;
  };
  const show = (on) => {
    root.classList.toggle('list-open', on);
    main.inert = on;
    say();
  };
  // The page writes its own value at each move.
  new MutationObserver(say).observe(button, { attributeFilter: ['aria-pressed'] });
  button.addEventListener('click', (event) => {
    if (!narrow.matches) return;
    event.stopImmediatePropagation();
    show(!isOpen());
  }, true);
  document.addEventListener('keydown', (event) => {
    // The text of a file over the list closes first.
    if (event.key !== 'Escape' || !isOpen() || event.defaultPrevented || one('.reading')) return;
    event.stopPropagation();
    show(false);
    button.focus();
  }, true);
  // A name that shows a part or a folder closes the list; a folder that only
  // opens its rows does not.
  aside.addEventListener('click', (event) => {
    if (!isOpen() || event.target.closest('.chev:not(.none), a, .file:not(.repository)')) return;
    const key = event.target.closest('.row')?.dataset.key;
    const before = `${state.open} ${state.sel}`;
    setTimeout(() => {
      const row = key !== undefined && one(`.row[data-key="${CSS.escape(key)}"]`);
      if (key === '' || before !== `${state.open} ${state.sel}` || row?.matches('.selected')) show(false);
    });
  }, true);
  return show;
}

// Starts the layout, and changes it with the width of the window.
export function start(page, narrow) {
  const { camera, state, fit } = page;
  const place = makeStart(page);
  const share = one('#share').lastChild;
  const words = share.data;
  const hint = document.createElement('span');
  hint.className = 'help';
  hint.textContent = 'Tap a box to see what it does. Drag to see more.';
  followFingers(page, narrow);
  const showList = makeList(page, narrow);
  // The page writes the note again at the first tap: the hint goes with it.
  const change = () => {
    const on = narrow.matches;
    camera.view.place = on ? place : null;
    share.data = on ? 'Share' : words;
    showList(false);
    if (on) one('.folded .card-fold')?.click();
    if (on && state.sel === null && state.follow === null) {
      one('#note').append(hint);
      one('#note').hidden = false;
    } else hint.remove();
    fit();
    document.documentElement.classList.add('phone-ready');
  };
  // A tap on a box opens its card, also when the changes are one line.
  one('#map').addEventListener('click', ({ target }) => {
    if (narrow.matches && target.closest('.box')) one('.folded .card-fold')?.click();
  }, true);
  narrow.addEventListener('change', change);
  change();
}
