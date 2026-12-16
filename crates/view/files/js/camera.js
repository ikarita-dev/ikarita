// The fit, the size and the move of the picture (12b, "The fit, the size
// and the move"): only the viewBox of the SVG changes, never a place
// (D96). The scale k is the width of the stage in px divided by the
// width of the viewBox.

const SMALLEST = 0.25;
const LARGEST = 3;
const LARGEST_FIT = 1.2;

// `room` gives the room of the small card at the right of the stage, or
// 0 with no small card.
function makeCamera(stage, svg, percent, room) {
  const camera = { k: 1, x: 0, y: 0, width: 0, height: 0 };
  // The top of the stage in the window at the last view, and whether a
  // fit was ever applied (the first layout).
  let top = stage.getBoundingClientRect().top;
  let fitted = false;
  // Whether the picture is still at the size and place of the last fit:
  // a move or a size of the reader ends it, a fit starts it again; a move
  // of the page itself does not change it (12b, "The fit"; D171, D191).
  let automatic = false;

  function size() {
    return { cw: stage.clientWidth, ch: stage.clientHeight };
  }

  function apply() {
    const { cw, ch } = size();
    if (cw === 0 || ch === 0) return;
    top = stage.getBoundingClientRect().top;
    svg.setAttribute('viewBox', `${camera.x} ${camera.y} ${cw / camera.k} ${ch / camera.k}`);
    percent.textContent = `${Math.round(camera.k * 100)}%`;
  }

  // The fit (12b): the level is centred in the free width, and a low
  // level is a little above the middle. With the small card, the free
  // width is the space at the left of the card, for each level. `after`
  // is the move that shows the selected box, which belongs to the fit.
  function fit(after) {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    // The line of facts lies over the bottom of the stage.
    const facts = stage.querySelector('.facts');
    const ah = ch - 26 - (facts ? facts.offsetHeight : 0) - 8;
    const c = room();
    const free = cw - c;
    const fitOf = (a) => Math.min(a / W, ah / H, LARGEST_FIT);
    const k = Math.max(fitOf(free - 16), 0.01);
    camera.k = k;
    camera.x = (W - free / k) / 2;
    camera.y = -26 / k - Math.max(0, ah / k - H) * 0.35;
    fitted = true;
    apply();
    if (after) after();
    automatic = true;
  }

  // The stage changed its size, and the window did not (12b): the note
  // shows or goes away. Before the first fit, this is the first layout,
  // so the picture fits. Else the scale stays, and the picture stays at
  // its place in the window: the stage only shows more or less of it.
  function follow() {
    if (!fitted) {
      fit();
      return;
    }
    const now = stage.getBoundingClientRect().top;
    camera.y += (now - top) / camera.k;
    apply();
  }

  // Multiplies k by the factor around a point of the stage in px.
  function scaleAt(factor, px, py) {
    // A fit can be under SMALLEST: then `−` keeps k.
    const k = Math.min(LARGEST, Math.max(Math.min(SMALLEST, camera.k), camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    automatic = false;
    apply();
  }

  // A move of the page itself (12b, "Showing a box"): it keeps whether
  // the picture is automatic (D191).
  function shift(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  // A move of the reader: the picture is no longer automatic.
  function moveBy(dx, dy) {
    automatic = false;
    shift(dx, dy);
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // In a frame the map is first not active: the wheel belongs to the page
  // around it. A press in the stage makes it active (the press keeps its
  // own effect); a press outside the stage, the loss of the focus of the
  // frame, or Escape as its last step make it not active (12b, "The map
  // in a frame"; D170). In the top window it is always active.
  const framed = inFrame();
  let active = !framed;
  const activate = (on) => {
    if (!framed) return;
    active = on;
    stage.classList.toggle('active', on);
  };
  // A touch in the stage does not make it active: touch has no wheel.
  document.addEventListener('pointerdown', (event) => {
    const inside = stage.contains(event.target);
    if (!(inside && event.pointerType === 'touch')) activate(inside);
  }, true);
  window.addEventListener('blur', () => activate(false));

  // The wheel: with Ctrl or Cmd (and a pinch), the size around the
  // pointer; without a key, the move. Not active: nothing, not prevented.
  stage.addEventListener('wheel', (event) => {
    if (!active) return;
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
    // The map in a frame takes the wheel; `release` ends it (Escape).
    isActive: () => framed && active,
    release: () => activate(false),
    scaleAtCentre,
    moveBy,
    shift,
    // The size of the picture of the level: the width and the height of
    // its places.
    setPicture(width, height) {
      camera.width = width;
      camera.height = height;
    },
  };
}

// A box that must show (12b, "Showing a box"): when it is not completely
// in the free area of the stage, the picture moves by the smallest amount
// that shows it, with 16 px of space. The free area is the stage less the
// room of the small card at the right (`room`, 0 with no small card) and
// the line of facts at the bottom.
function revealBox(stage, box, camera, room) {
  const s = stage.getBoundingClientRect();
  const r = box.querySelector('.shape').getBoundingClientRect();
  const facts = stage.querySelector('.facts');
  const bottom = s.bottom - (facts ? facts.offsetHeight : 0);
  const by = (low, high, start, end) => {
    if (low >= start && high <= end) return 0;
    return low < start || high - low > end - start - 32 ? start + 16 - low : end - 16 - high;
  };
  const dx = by(r.left, r.right, s.left, s.right - room);
  const dy = by(r.top, r.bottom, s.top, bottom);
  if (dx !== 0 || dy !== 0) camera.shift(dx, dy);
}

// The move with the main button on the empty stage (12b). A press and a
// release less than 3 px apart is a click: `onClick` gets it. In a frame
// a touch never moves the picture: the browser scrolls the page around
// it, and a tap is still a click (12b, "The map in a frame"; D170).
function followDrag(svg, camera, onClick) {
  const framed = inFrame();
  let press = null;
  svg.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest('.box')) return;
    const still = framed && event.pointerType === 'touch';
    press = { x: event.clientX, y: event.clientY, lastX: event.clientX, lastY: event.clientY, moved: false, still };
    if (still) return;
    try {
      svg.setPointerCapture(event.pointerId);
    } catch (error) {
      // A pointer that is no longer active: the move works without it.
    }
  });
  svg.addEventListener('pointermove', (event) => {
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
  svg.addEventListener('pointerup', (event) => end(event, true));
  svg.addEventListener('pointercancel', (event) => end(event, false));
}
