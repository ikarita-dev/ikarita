// The fit, the size and the move of the picture (12b): only the viewBox
// changes, never a place (D96). The scale k = stage px / viewBox width.

const SMALLEST = 0.25;
const LARGEST = 3;
const LARGEST_FIT = 1.5;
// The numbers of a way must be readable; a small window shows its way.
const READABLE = 0.5;
// The scale that a way gets when it has the room.
const CLEAR = 0.75;

// The dot grid of the stage moves with the picture: one dot each 20
// points, a step of 12 to 48 px on the screen, so that the dots never
// become a haze (D499).
function placeDots(stage, x, y, k) {
  let step = 20 * k;
  while (step < 12) step *= 2;
  while (step > 48) step /= 2;
  stage.style.setProperty('--dot-step', `${step}px`);
  stage.style.setProperty('--dot-x', `${(-x * k) % step}px`);
  stage.style.setProperty('--dot-y', `${(-y * k) % step}px`);
}

const factsHeight = (stage) => stage.querySelector('.facts')?.offsetHeight ?? 0;

// `room()`: the room of the small card at the right of the stage, or 0.
function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0, start: 0 };
  // The top of the stage at the last view, and whether a fit was ever
  // applied. Before the first fit nothing asks for a size: the browser then
  // lays out the page one time for the first picture (12g).
  let top = 0;
  let fitted = false;
  // True from a fit to a move or a size of the reader (D171, D191).
  let automatic = false;
  // The room of the card at the last fit (D326).
  let fitRoom = 0;
  // While the page follows an address (35a): the boxes of its way, its
  // lines with their words, and the height over the card.
  let way = null;
  // While a list stands beside the picture: the picture is left of it.
  let beside = false;

  function size() {
    return { cw: stage.clientWidth, ch: stage.clientHeight };
  }

  function apply() {
    const { cw, ch } = size();
    if (cw === 0 || ch === 0) return;
    top = stage.getBoundingClientRect().top;
    svg.setAttribute('viewBox', `${camera.x} ${camera.y} ${cw / camera.k} ${ch / camera.k}`);
    placeDots(stage, camera.x, camera.y, camera.k);
    percent.textContent = `${Math.round(camera.k * 100)}%`;
    // The head of the frame stays at the left side of the stage (D331).
    const head = svg.querySelector('.frame-head');
    if (head) {
      const [x, y, end] = head.dataset.at.split(' ');
      head.setAttribute('transform', `translate(${Math.max(x, Math.min(camera.x + 8 / camera.k, end))} ${y})`);
    }
  }

  // k of the full width, a low level a little above the middle (12b).
  // `after` shows the selected box.
  function fit(after) {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height - camera.start;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    // The line of facts lies over the bottom of the stage.
    const ah = ch - factsHeight(stage) - 8;
    // The card never changes k: a readable picture goes under the card,
    // from 8 px at the left; else it is centred left of the card (D331).
    fitRoom = room();
    const scale = (width, height) => Math.max(Math.min((width - 16) / W, height / H, LARGEST_FIT), 0.01);
    if (way) fitWay(Math.min(cw - fitRoom, window.innerWidth), Math.min(ah, way.height()), scale);
    else {
      const k = scale(beside ? cw - fitRoom : cw, ah);
      camera.k = k;
      camera.x = (W - Math.max(cw - fitRoom, W * k + 16) / k) / 2;
      camera.y = camera.start - Math.max(0, ah / k - H) * 0.35;
    }
    fitted = true;
    apply();
    if (after) after();
    automatic = true;
  }

  // The way of an address left of the card (35a): each lit part shows, at the
  // scale of the complete picture or at 75 %, and what is not on the way can
  // leave the window. A wider way gets smaller, but never too small to read;
  // then the most of its boxes show.
  function fitWay(width, height, scale) {
    // The stage has a new width: first the picture at its scale.
    apply();
    const s = stage.getBoundingClientRect();
    const [boxes, all] = [way.boxes, [...way.boxes, ...way.lines]].map((nodes) => nodes.map((node) => {
      const r = (node.querySelector('.shape, .path') || node).getBoundingClientRect();
      return [[(r.left - s.left) / camera.k + camera.x, r.width / camera.k], [(r.top - s.top) / camera.k + camera.y, r.height / camera.k]];
    }));
    const sides = [[width, camera.width, 0.5], [height, camera.height, 0.35]].map(([room, whole, part], at) => {
      const own = boxes.map((box) => box[at]).sort((a, b) => a[0] - b[0]);
      const first = Math.min(...all.map((item) => item[at][0]));
      return { room: room - 24, whole, part, own, first, length: Math.max(...all.map(({ [at]: [from, size] }) => from + size)) - first };
    });
    const k = Math.max(window.innerWidth > 760 ? READABLE : 0, Math.min(Math.max(scale(stage.clientWidth, height), CLEAR), ...sides.map(({ room, length }) => room / length)));
    camera.k = k;
    [camera.x, camera.y] = sides.map(({ room, whole, part, own, first, length }) => {
      if (whole * k <= room) return (whole - (room + 24) / k) * part;
      // k can be exactly room / length: one pixel for the rounding.
      if (length * k <= room + 1) return Math.min(first, Math.max(0, first + length - room / k)) - 12 / k;
      const shown = ([at]) => own.filter(([from, size]) => from >= at && (from + size - at) * k <= room).length;
      return own.reduce((best, box) => (shown(box) > shown(best) ? box : best))[0] - 12 / k;
    });
  }

  // A new size of the stage, not of the window (the note, 12b): the first
  // layout fits; later the scale and the place stay.
  function follow() {
    if (!fitted) {
      fit();
      return;
    }
    const now = stage.getBoundingClientRect().top;
    camera.y += (now - top) / camera.k;
    apply();
  }

  function scaleAt(factor, px, py) {
    // A fit can be under SMALLEST: then `−` keeps k.
    const k = Math.min(LARGEST, Math.max(Math.min(SMALLEST, camera.k), camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    automatic = false;
    apply();
  }

  // A move of the page itself keeps the automatic fit (12b, "Showing a
  // box"; D191).
  function shift(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  function moveBy(dx, dy) {
    automatic = false;
    shift(dx, dy);
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // In a frame the wheel first belongs to the page around it. A press in
  // the stage makes the map active; a press outside, the loss of the focus
  // or Escape ends it (D170).
  const framed = inFrame();
  let active = !framed;
  const activate = (on) => {
    if (!framed) return;
    active = on;
    stage.classList.toggle('active', on);
  };
  // A touch in the stage does not make it active: touch has no wheel.
  on(document, 'pointerdown', (event) => {
    const inside = stage.contains(event.target);
    if (!(inside && event.pointerType === 'touch')) activate(inside);
  }, true);
  on(window, 'blur', () => activate(false));

  // Ctrl or Cmd (and a pinch) sizes around the pointer; no key moves. Not
  // active, or over the card or the legend: not prevented, so the card
  // scrolls (D332).
  on(stage, 'wheel', (event) => {
    if (!active || event.target.closest('.card, .legend')) return;
    event.preventDefault();
    const box = stage.getBoundingClientRect();
    if (event.ctrlKey || event.metaKey) {
      scaleAt(Math.exp(-event.deltaY * 0.01), event.clientX - box.left, event.clientY - box.top);
    } else {
      moveBy(-event.deltaX, -event.deltaY);
    }
  }, { passive: false });

  return {
    fit,
    follow,
    isAutomatic: () => automatic,
    // The card changed the free width since the automatic fit (12b, D326).
    roomChanged: () => automatic && fitRoom !== room(),
    // The card is folded or shown: the picture stays (12e).
    keepRoom() {
      fitRoom = room();
    },
    // The map in a frame takes the wheel; `release` ends it (Escape).
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAtCentre,
    // { boxes, lines, height }, or null for no address.
    setWay(next) {
      way = next;
    },
    setBeside(on) {
      beside = on;
    },
    moveBy,
    shift,
    setPicture(width, height, start) {
      camera.start = start;
      camera.width = width;
      camera.height = height;
      if (fitted) apply();
    },
  };
}

// The smallest move that shows a box with 16 px of space in the free area:
// the stage less `room` and the line of facts (12b).
function revealBox(stage, box, camera, room) {
  const s = stage.getBoundingClientRect();
  const r = box.querySelector('.shape').getBoundingClientRect();
  const bottom = s.bottom - factsHeight(stage);
  const by = (low, high, start, end) => {
    if (low >= start && high <= end) return 0;
    return low < start || high - low > end - start - 32 ? start + 16 - low : end - 16 - high;
  };
  const dx = by(r.left, r.right, s.left, s.right - room);
  const dy = by(r.top, r.bottom, s.top, bottom);
  if (dx !== 0 || dy !== 0) camera.shift(dx, dy);
}

// The size and the start of the picture: a bare map has no box of home (12b).
function bareHome(svg, { path, frame }, { width, height }) {
  const alone = document.querySelector('.bare-map') && path.length === 1 && frame;
  svg.classList.toggle('no-path', !!alone);
  return alone ? [width, height - 10, frame.y - 14] : [width, height, 0];
}

// What a press on the map works on; the rest is the empty stage.
const PRESSED = '.box, .crumb, .more-row';

// The move with the main button on the empty stage (12b); less than 3 px
// is a click. In a frame a touch never moves the picture (D170).
function followDrag(svg, camera, onClick) {
  const framed = inFrame();
  let press = null;
  on(svg, 'pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest(PRESSED)) return;
    const still = framed && event.pointerType === 'touch';
    press = { x: event.clientX, y: event.clientY, lastX: event.clientX, lastY: event.clientY, moved: false, still };
    if (still) return;
    try {
      svg.setPointerCapture(event.pointerId);
    } catch (error) {
      // A pointer that is no longer active: the move works without it.
    }
  });
  on(svg, 'pointermove', (event) => {
    if (!press || press.still) return;
    if (!press.moved && Math.hypot(event.clientX - press.x, event.clientY - press.y) >= 3) {
      press.moved = true;
      svg.classList.add('moving');
    }
    if (press.moved) {
      camera.moveBy(event.clientX - press.lastX, event.clientY - press.lastY);
    }
    press.lastX = event.clientX;
    press.lastY = event.clientY;
  });
  const end = (event, click) => {
    if (!press) return;
    if (click && !press.moved) onClick();
    press = null;
    svg.classList.remove('moving');
    if (svg.hasPointerCapture(event.pointerId)) svg.releasePointerCapture(event.pointerId);
  };
  on(svg, 'pointerup', (event) => end(event, true));
  on(svg, 'pointercancel', (event) => end(event, false));
}
