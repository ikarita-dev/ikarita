// The motion between two views (12b, "The motion"; issue #6, D292): the
// boxes, the frame, the lines and the viewBox go to the places of the new
// view in 0.2 s, ease-out; the tool calculated both (D91). A changed
// route goes through the forms between its old and new points, so a line
// never leaves its boxes. What only the new view has comes in during the
// second half. With `prefers-reduced-motion: reduce`, all jump.

const MOTION_MS = 200;
// The points of a route for the change of its form.
const SAMPLES = 40;
let motionRun = 0;

// A place can be as small as `-4e-14`: its `e` is a part of the number.
const numbersOf = (text) => ((text || '').match(/-?[\d.]+(?:e[-+]?\d+)?/g) || []).map(Number);
const between = (a, b, t) => a + (b - a) * t;
const keyOf = (line) => lineKey(line.dataset.from, line.dataset.to);
// The opacity at the time p; at the end no attribute stays, as in a jump.
function fade(node, p, opacity) {
  if (p < 1) node.style.opacity = opacity;
  else node.removeAttribute('style');
}

// The points along `d`, measured on the path of the line.
function samplesOf(path, d) {
  path.setAttribute('d', d);
  const length = path.getTotalLength();
  return Array.from({ length: SAMPLES + 1 }, (_, i) => path.getPointAtLength(length * i / SAMPLES));
}

// The drawing before a new view; it also stops a motion that runs.
function motionBefore(svg) {
  motionRun += 1;
  const boxes = new Map();
  for (const box of svg.querySelectorAll('.boxes > .box')) boxes.set(box.dataset.part, box.getAttribute('transform'));
  const lines = new Map();
  for (const line of svg.querySelectorAll('.lines > .line')) {
    lines.set(keyOf(line), { d: line.querySelector('.path').getAttribute('d'), head: line.querySelector('.head').getAttribute('d') });
  }
  const frame = svg.querySelector('.frame');
  return { boxes, lines, frame: frame && frame.getAttribute('height'), view: svg.getAttribute('viewBox') };
}

// Each step sets its attributes at the time p (0 to 1) and the eased time
// e; at p = 1 each element is as the view drew it.
function motionSteps(svg, before) {
  const steps = [];
  const comeIn = (nodes) => steps.push((p) => {
    for (const node of nodes) fade(node, p, Math.max(0, 2 * p - 1));
  });
  for (const box of svg.querySelectorAll('.boxes > .box')) {
    const old = before.boxes.get(box.dataset.part);
    const now = box.getAttribute('transform');
    if (old === undefined) comeIn([box]);
    else if (old !== now) {
      const [ax, ay] = numbersOf(old);
      const [bx, by] = numbersOf(now);
      steps.push((p, e) => box.setAttribute('transform', p < 1 ? `translate(${between(ax, bx, e)} ${between(ay, by, e)})` : now));
    }
  }
  for (const line of svg.querySelectorAll('.lines > .line')) {
    const old = before.lines.get(keyOf(line));
    const path = line.querySelector('.path');
    const d = path.getAttribute('d');
    if (old === undefined) comeIn(line.querySelectorAll('.path, .head, .sign'));
    else if (old.d !== d) {
      const from = samplesOf(path, old.d);
      const points = samplesOf(path, d);
      const head = line.querySelector('.head');
      // The tip of an arrow is the first point of its path.
      const [ax, ay] = numbersOf(old.head);
      const [bx, by] = numbersOf(head.getAttribute('d'));
      const signs = line.querySelectorAll('.sign');
      steps.push((p, e) => {
        path.setAttribute('d', p < 1 ? `M${points.map((b, i) => `${between(from[i].x, b.x, e)} ${between(from[i].y, b.y, e)}`).join('L')}` : d);
        if (p < 1) head.setAttribute('transform', `translate(${(ax - bx) * (1 - e)} ${(ay - by) * (1 - e)})`);
        else head.removeAttribute('transform');
        for (const node of signs) fade(node, p, p * p);
      });
    }
  }
  const frame = svg.querySelector('.frame');
  const height = frame && frame.getAttribute('height');
  if (frame && before.frame && before.frame !== height) {
    steps.push((p, e) => frame.setAttribute('height', p < 1 ? between(+before.frame, +height, e) : height));
  }
  const view = svg.getAttribute('viewBox');
  if (before.view && before.view !== view) {
    const a = numbersOf(before.view);
    const b = numbersOf(view);
    let set = null;
    steps.push((p, e) => {
      // A move or a size of the reader during the motion wins.
      if (set !== null && svg.getAttribute('viewBox') !== set) return;
      set = p < 1 ? a.map((n, i) => between(n, b[i], e)).join(' ') : view;
      svg.setAttribute('viewBox', set);
      const [x, y, w] = numbersOf(set);
      placeDots(svg.parentNode, x, y, svg.clientWidth / w);
    });
  }
  return steps;
}

function motionAfter(svg, before) {
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const run = motionRun;
  const steps = motionSteps(svg, before);
  if (steps.length === 0) return;
  const start = performance.now();
  const frame = (time) => {
    if (run !== motionRun) return;
    const p = Math.min(1, Math.max(0, time - start) / MOTION_MS);
    const e = 1 - (1 - p) ** 3;
    for (const step of steps) step(p, e);
    if (p < 1) requestAnimationFrame(frame);
  };
  frame(start);
  requestAnimationFrame(frame);
}
