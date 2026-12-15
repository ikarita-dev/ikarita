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
  // level is a little above the middle. A small level goes into the space
  // at the left of the small card; a large level keeps the full width.
  function fit() {
    const { cw, ch } = size();
    const W = camera.width;
    const H = camera.height;
    if (cw === 0 || ch === 0 || W === 0 || H === 0) return;
    const ah = ch - 26 - 14;
    const fitOf = (a) => Math.min(a / W, ah / H, LARGEST_FIT);
    let k = Math.max(fitOf(cw - 16), 0.01);
    let free = cw;
    const c = room();
    const ks = fitOf(cw - c - 32);
    if (c > 0 && ks >= Math.min(0.85 * k, 0.8)) {
      k = ks;
      free = cw - c - 16;
    }
    camera.k = k;
    camera.x = (W - free / k) / 2;
    camera.y = -26 / k - Math.max(0, ah / k - H) * 0.35;
    fitted = true;
    apply();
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
    const k = Math.min(LARGEST, Math.max(SMALLEST, camera.k * factor));
    camera.x += px / camera.k - px / k;
    camera.y += py / camera.k - py / k;
    camera.k = k;
    apply();
  }

  function moveBy(dx, dy) {
    camera.x -= dx / camera.k;
    camera.y -= dy / camera.k;
    apply();
  }

  function scaleAtCentre(factor) {
    const { cw, ch } = size();
    scaleAt(factor, cw / 2, ch / 2);
  }

  // The wheel: with Ctrl or Cmd (and a pinch), the size around the
  // pointer; without a key, the move.
  stage.addEventListener('wheel', (event) => {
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
    scaleAtCentre,
    moveBy,
    // The size of the picture of the level: the width and the height of
    // its places.
    setPicture(width, height) {
      camera.width = width;
      camera.height = height;
    },
  };
}

// A box that gets the focus of the keyboard and is not completely in the
// stage: the picture moves by the smallest amount that shows it, with
// 16 px of space (12b).
function revealBox(stage, box, camera) {
  const s = stage.getBoundingClientRect();
  const r = box.querySelector('.shape').getBoundingClientRect();
  const by = (low, high, start, end) => {
    if (low >= start && high <= end) return 0;
    return low < start ? start + 16 - low : end - 16 - high;
  };
  const dx = by(r.left, r.right, s.left, s.right);
  const dy = by(r.top, r.bottom, s.top, s.bottom);
  if (dx !== 0 || dy !== 0) camera.moveBy(dx, dy);
}

// The move with the main button on the empty stage (12b). A press and a
// release less than 3 px apart is a click: `onClick` gets it.
function followDrag(svg, camera, onClick) {
  let press = null;
  svg.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || event.target.closest('.box')) return;
    press = { x: event.clientX, y: event.clientY, lastX: event.clientX, lastY: event.clientY, moved: false };
    svg.setPointerCapture(event.pointerId);
  });
  svg.addEventListener('pointermove', (event) => {
    if (!press) return;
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
