// The layout for a narrow screen (12h): what `phone.css` cannot do. The page
// loads this file by its address only in a window under 1024 px (`narrow.js`).

const { classList } = document.documentElement;
const one = (selector) => document.querySelector(selector);
const on = (node, type, act) => node.addEventListener(type, act, true);
const apart = (a, b) => Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);

// The scale of the start, and the width that shows the first box and the
// start of the next one at this scale.
const START = 0.85;
const WIDTH = 460;
// The part of the next box that the start shows, and the rest of the first box.
const NEXT = 0.6;
const REST = 48;
// A tap takes a target this near to it.
const NEAR = 22;
const TARGETS = '.box:not(.open-folder), .more-row, .crumb';

// The place and the size of a box in the picture.
const placeOf = (node) => {
  const { width, height } = node.getBBox();
  return [...node.getAttribute('transform').match(/[\d.-]+/g).map(Number), width, height];
};

// The left side of the start. When the screen then shows more of the boxes,
// it moves to the right until the box beside the first one shows too: a first
// box that only passes a request on says nothing about the app. The first box
// stays complete when the next one can say its name beside it. A first box that
// takes most of the screen starts at its left side, with its name. With no box
// beside the first one, no number is larger than `from`.
function moveStart(from, top, wide, high) {
  const shared = (a, b, c, d) => Math.max(0, Math.min(a + b, c + d) - Math.max(a, c));
  const boxes = [...document.querySelectorAll('#map .box:not(.path-box, .open-folder, .quiet-box)')].map(placeOf)
    .sort(([a, b], [c, d]) => a + b - c - d);
  const [x, y, width, height] = boxes[0] ?? [];
  const [nextX, , size] = boxes.find(([a, b, , d]) => a >= x + width && shared(b, d, y, height) > 0) ?? [];
  if (width > wide * 0.6) return x - 8;
  const seen = (at) => boxes.reduce((sum, [a, b, c, d]) => sum + shared(a, c, at, wide) * shared(b, d, top, high), 0);
  const to = shared(nextX, size, x - 8, wide) > size / 3 ? x - 8 : Math.min(nextX + size * NEXT - wide, x + width - REST);
  return to > from && seen(to) > seen(from) ? to : from;
}

// The start of a picture that is too large to read on this screen: at the
// word `request`, else at its first box, with the top of its frame. An open
// folder starts at the left side of its frame, with the end of the arrows to
// it: who asks it is one swipe away. `Fit` shows all of it.
function makeStart({ camera: { view }, state, parts }) {
  let [last, whole] = [];
  on(one('#fit'), 'click', () => { whole = true; });
  return (width, height) => {
    const now = [state.open, view.width, view.height, view.start, width].join();
    const k = Math.min(START, width / WIDTH);
    const isKnown = now === last;
    last = now;
    if (whole || Math.min((width - 16) / view.width, height / (view.height - view.start)) >= k) {
      whole = false;
      return false;
    }
    // The same picture: it stays where it is, also when a panel opens.
    if (isKnown) return true;
    const word = one('#map .request:not(.shared) .line-word')?.getBBox();
    const first = one('#map .boxes > .box');
    const frame = one('#map .frame')?.getBBox();
    const [x, y, size] = first ? placeOf(first) : [0, 0, 0];
    view.k = k;
    const [left, at] = word ? [word.x - 8 / k, word.y] : [Math.max(-8 / k, x + (size - width / k) / 2), y];
    view.y = Math.max(view.start, (frame?.y ?? 0) - 12 / k);
    // The way in stays on the screen when the frame is high.
    if ((at - view.y) * k > height * 0.7) view.y = at - height * 0.4 / k;
    view.x = frame && (parts.get(state.open)?.role ?? 'app') !== 'app' ? frame.x - REST : moveStart(left, view.y, width / k, height / k);
    return true;
  };
}

// The target nearest to a tap that hits none (44 px for each finger).
function nearest(svg, { target, clientX, clientY }) {
  if (target.closest(`${TARGETS}, .inside`)) return null;
  const far = (node) => {
    const { left, right, top, bottom } = node.getBoundingClientRect();
    return Math.hypot(Math.max(left - clientX, 0, clientX - right), Math.max(top - clientY, 0, clientY - bottom));
  };
  return [...svg.querySelectorAll(TARGETS)].map((node) => [far(node), node]).filter(([length]) => length <= NEAR).sort(([a], [b]) => a - b)[0]?.[1];
}

// The fingers on the map: one moves it, also from a box, and two make it
// larger or smaller around the point between them. The page itself handles
// each other pointer.
function followFingers({ camera }, narrow) {
  const [stage, svg] = ['#stage', '#map'].map(one);
  const fingers = new Map();
  let [from, moved, aim] = [];
  const listen = (type, act) => on(stage, type, (event) => narrow.matches && svg.contains(event.target) && act(event));
  listen('pointerdown', (event) => {
    // The first finger on the screen: the end of an older one was not heard, for
    // example because the window became wide under it.
    if (event.isPrimary) fingers.clear();
    if (fingers.size === 0) [from, moved, aim] = [event];
    if (event.pointerType !== 'touch') return;
    fingers.set(event.pointerId, event);
    moved ||= fingers.size > 1;
  });
  listen('pointermove', (event) => {
    if (!fingers.has(event.pointerId)) return;
    event.stopPropagation();
    // A finger that moves less than 8 px is a tap.
    if (!moved && apart(event, from) < 8) return;
    moved = true;
    // The point between the first two fingers and their distance.
    const pair = () => {
      const [a, b = a] = fingers.values();
      return [(a.clientX + b.clientX) / 2, (a.clientY + b.clientY) / 2, apart(a, b)];
    };
    const [oldX, oldY, before] = pair();
    fingers.set(event.pointerId, event);
    const [x, y, after] = pair();
    camera.moveBy(x - oldX, y - oldY);
    const { left, top } = stage.getBoundingClientRect();
    if (before * after > 0) camera.scaleAt(after / before, x - left, y - top);
  });
  // After a fast move a browser can hold a gesture of its own, and the next tap
  // only stops it (Chromium on Linux). A move that it does not get has none.
  listen('touchmove', (event) => {
    if (moved) event.preventDefault();
  });
  const end = (event) => {
    if (!fingers.delete(event.pointerId)) return;
    if (event.type === 'pointerup' && !moved) aim = nearest(svg, event);
    if (!moved && !aim) return;
    // Not a tap on the empty map: the page ends its press with no click.
    event.stopPropagation();
    svg.dispatchEvent(new PointerEvent('pointercancel', event));
  };
  listen('pointerup', end);
  listen('pointercancel', end);
  listen('click', (event) => {
    if (!event.isTrusted || event.detail === 0 || !(moved || aim)) return;
    event.stopPropagation();
    if (!moved) aim.dispatchEvent(new MouseEvent('click', event));
  });
}

// The list "Parts" over the screen. The page keeps its own choice for a wide
// window, so this one has a class of its own.
function makeList({ state }, narrow) {
  const [button, aside, main] = ['#parts', '#aside', '#stage'].map(one);
  const isOpen = () => classList.contains('list-open');
  const position = () => `${state.open} ${state.sel}`;
  const say = () => {
    const pressed = String(narrow.matches ? isOpen() : !aside.hidden);
    if (button.ariaPressed !== pressed) button.ariaPressed = pressed;
    button.lastChild.data = isOpen() ? 'Close' : 'Parts';
  };
  const show = (on) => {
    classList.toggle('list-open', on);
    main.inert = on;
    say();
  };
  // The page writes its own value at each move.
  new MutationObserver(say).observe(button, { attributeFilter: ['aria-pressed'] });
  on(button, 'click', (event) => {
    if (!narrow.matches) return;
    event.stopImmediatePropagation();
    show(!isOpen());
  });
  on(document, 'keydown', (event) => {
    // The text of a file over the list closes first.
    if (event.key !== 'Escape' || !isOpen() || event.defaultPrevented || one('.reading')) return;
    event.stopPropagation();
    show(false);
    button.focus();
  });
  // A name that shows a part or a folder closes the list; a folder that only
  // opens its rows does not.
  on(aside, 'click', (event) => {
    if (!isOpen() || event.target.closest('.chev:not(.none), a, .file:not(.repository)')) return;
    const key = event.target.closest('.row')?.dataset.key;
    const before = position();
    setTimeout(() => {
      const row = key && one(`.row[data-key="${CSS.escape(key)}"]`);
      if (key === '' || before !== position() || row?.matches('.selected')) show(false);
    });
  });
  return show;
}

// Starts the layout, and changes it with the width of the window.
export function start(page, narrow) {
  const { camera, state, fit } = page;
  const place = makeStart(page);
  const share = one('#share').lastChild;
  const words = share.data;
  const hint = Object.assign(document.createElement('span'), {
    className: 'help', textContent: 'Tap a box to see what it does. Drag to see more.',
  });
  followFingers(page, narrow);
  const showList = makeList(page, narrow);
  // The page writes the note again at the first tap: the hint goes with it.
  const change = () => {
    const { matches } = narrow;
    camera.view.place = matches ? place : null;
    share.data = matches ? 'Share' : words;
    showList(false);
    if (matches) one('.folded .card-fold')?.click();
    if (matches && (state.sel ?? state.follow) === null) {
      one('#note').append(hint);
      one('#note').hidden = false;
    } else hint.remove();
    fit();
    classList.add('phone-ready');
  };
  // A tap on a box opens its card, also when the changes are one line.
  on(one('#map'), 'click', ({ target }) => {
    if (narrow.matches && target.closest('.box')) one('.folded .card-fold')?.click();
  });
  narrow.addEventListener('change', change);
  change();
}
