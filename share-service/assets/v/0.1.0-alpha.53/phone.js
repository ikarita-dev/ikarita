
const one = (selector) => document.querySelector(selector);
const on = (node, type, act) => node.addEventListener(type, act, true);
const rectOf = (node) => node.getBoundingClientRect();
const apart = (a, b) => Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY);

const START = 0.85;
const START_WIDTH = 460;
const NEXT = 0.6;
const REST = 48;
const TAP = 8;
const NEAR = 22;
const TARGETS = '.box:not(.open-folder), .more-row, .crumb';

const placeOf = (node) => {
  const { width, height } = node.getBBox();
  return [...node.getAttribute('transform').match(/[\d.-]+/g).map(Number), width, height];
};

function moveStart(from, top, wide, high) {
  const shared = (a, b, c, d) => Math.max(0, Math.min(a + b, c + d) - Math.max(a, c));
  const boxes = [...document.querySelectorAll('#map .box:not(.path-box, .open-folder, .quiet-box)')].map(placeOf)
    .sort(([a, b], [c, d]) => a + b - c - d);
  const [x, y, width, height] = boxes[0] ?? [];
  const [nextX, , size] = boxes.find(([a, b, , d]) => a >= x + width && shared(b, d, y, height) > 0) ?? [];
  if (!size) return from;
  const seen = (at) => boxes.reduce((sum, [a, b, c, d]) => sum + shared(a, c, at, wide) * shared(b, d, top, high), 0);
  const to = shared(nextX, size, x - 8, wide) > size / 3 ? x - 8 : Math.min(nextX + size * NEXT - wide, x + width - REST);
  return to > from && seen(to) > seen(from) ? to : from;
}

function makeStart({ camera: { view }, state }) {
  let [last, whole] = [];
  on(one('#fit'), 'click', () => { whole = true; });
  return (width, height) => {
    const now = [state.open, view.width, view.height, view.start, width].join();
    const k = Math.min(START, width / START_WIDTH);
    const isKnown = now === last;
    last = now;
    if (whole || Math.min((width - 16) / view.width, height / (view.height - view.start)) >= k) {
      whole = false;
      return false;
    }
    if (isKnown) return true;
    const word = one('#map .request:not(.shared) .line-word')?.getBBox();
    const first = one('#map .boxes > .box');
    const [x, y, size] = first ? placeOf(first) : [0, 0, 0];
    view.k = k;
    const [left, at] = word ? [word.x - 8 / k, word.y] : [Math.max(-8 / k, x + size / 2 - width / 2 / k), y];
    view.y = Math.max(view.start, (one('#map .frame')?.getBBox().y ?? 0) - 12 / k);
    if ((at - view.y) * k > height * 0.7) view.y = at - height * 0.4 / k;
    view.x = moveStart(left, view.y, width / k, height / k);
    return true;
  };
}

function nearest(svg, { target, clientX, clientY }) {
  if (target.closest(`${TARGETS}, .inside`)) return null;
  const far = (node) => {
    const { left, right, top, bottom } = rectOf(node);
    return Math.hypot(Math.max(left - clientX, 0, clientX - right), Math.max(top - clientY, 0, clientY - bottom));
  };
  return [...svg.querySelectorAll(TARGETS)].map((node) => [far(node), node]).filter(([length]) => length <= NEAR).sort(([a], [b]) => a - b)[0]?.[1];
}

function followFingers({ camera }, narrow) {
  const [stage, svg] = ['#stage', '#map'].map(one);
  const fingers = new Map();
  let [from, moved, aim] = [];
  const listen = (type, act) => on(stage, type, (event) => {
    if (narrow.matches && svg.contains(event.target)) act(event);
  });
  listen('pointerdown', (event) => {
    if (event.isPrimary) fingers.clear();
    if (fingers.size === 0) [from, moved, aim] = [event, false, null];
    if (event.pointerType !== 'touch') return;
    fingers.set(event.pointerId, event);
    if (fingers.size > 1) moved = true;
  });
  listen('pointermove', (event) => {
    if (!fingers.has(event.pointerId)) return;
    event.stopPropagation();
    if (!moved && apart(event, from) < TAP) return;
    moved = true;
    const pair = () => {
      const [a, b = a] = fingers.values();
      return [(a.clientX + b.clientX) / 2, (a.clientY + b.clientY) / 2, apart(a, b)];
    };
    const [oldX, oldY, before] = pair();
    fingers.set(event.pointerId, event);
    const [x, y, after] = pair();
    camera.moveBy(x - oldX, y - oldY);
    const { left, top } = rectOf(stage);
    if (before > 0 && after > 0) camera.scaleAt(after / before, x - left, y - top);
  });
  listen('touchmove', (event) => {
    if (moved) event.preventDefault();
  });
  const end = (event) => {
    if (!fingers.delete(event.pointerId)) return;
    if (event.type === 'pointerup' && !moved) aim = nearest(svg, event);
    if (!moved && !aim) return;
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

function makeList({ state }, narrow) {
  const [button, aside, main] = ['#parts', '#aside', '#stage'].map(one);
  const { classList } = document.documentElement;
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
  new MutationObserver(say).observe(button, { attributeFilter: ['aria-pressed'] });
  on(button, 'click', (event) => {
    if (!narrow.matches) return;
    event.stopImmediatePropagation();
    show(!isOpen());
  });
  on(document, 'keydown', (event) => {
    if (event.key !== 'Escape' || !isOpen() || event.defaultPrevented || one('.reading')) return;
    event.stopPropagation();
    show(false);
    button.focus();
  });
  on(aside, 'click', (event) => {
    if (!isOpen() || event.target.closest('.chev:not(.none), a, .file:not(.repository)')) return;
    const key = event.target.closest('.row')?.dataset.key;
    const before = position();
    setTimeout(() => {
      const row = key !== undefined && one(`.row[data-key="${CSS.escape(key)}"]`);
      if (key === '' || before !== position() || row?.matches('.selected')) show(false);
    });
  });
  return show;
}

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
  const change = () => {
    const { matches } = narrow;
    camera.view.place = matches ? place : null;
    share.data = matches ? 'Share' : words;
    showList(false);
    if (matches) one('.folded .card-fold')?.click();
    if (matches && state.sel === null && state.follow === null) {
      one('#note').append(hint);
      one('#note').hidden = false;
    } else hint.remove();
    fit();
    document.documentElement.classList.add('phone-ready');
  };
  on(one('#map'), 'click', ({ target }) => {
    if (narrow.matches && target.closest('.box')) one('.folded .card-fold')?.click();
  });
  narrow.addEventListener('change', change);
  change();
}
