// The marks on the drawing (12c, "A mark on a box", "A mark on a line in
// the change view", "The impact view"): each mark sets classes on the
// group of a box or of a line, the word of the mark on a box, and the
// sign of a new or a removed line. The style gives the colours.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'seed', 'stale'];

// Removes each mark of the drawing.
function clearMarks(svg) {
  svg.classList.remove('has-focus');
  for (const node of svg.querySelectorAll('.box, .line, .frame')) node.classList.remove(...MARK_CLASSES);
  for (const word of svg.querySelectorAll('.mark-word, .stale-word')) {
    word.hidden = true;
    word.textContent = '';
  }
  // Only the signs of the lines: the button `<n> inside ›` has a sign too.
  for (const sign of svg.querySelectorAll('.line > .sign')) sign.remove();
  for (const box of svg.querySelectorAll('.box')) box.setAttribute('aria-label', box.dataset.label);
}

// One mark on a box: its classes, its word, and the word in its label.
// `mark` is { classes, word, stale }.
function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  const word = box.querySelector('.mark-word');
  // The last path box shows the sign of the mark (20b); the frame takes
  // its colour and its pattern.
  const path = box.classList.contains('path-box');
  word.textContent = path ? mark.word[0] : mark.word;
  if (path) box.ownerSVGElement.querySelector('.frame').classList.add('marked', ...mark.classes);
  word.hidden = false;
  if (mark.stale) {
    box.classList.add('stale');
    const stale = box.querySelector('.stale-word');
    stale.textContent = NOT_UPDATED;
    stale.hidden = false;
  }
  box.setAttribute('aria-label', `${box.dataset.label}, ${mark.word}${mark.stale ? `, ${NOT_UPDATED}` : ''}`);
}

// The point of a path where the sign of its line goes: the half of its
// length, or the first of 0.4, 0.6, 0.3 and 0.7 that is not within 12
// points of the top or of the bottom of the frame (12c).
function signPoint(path, frame) {
  const length = path.getTotalLength();
  const near = (point) => frame !== null
    && point.x > frame.x - 12 && point.x < frame.x + frame.width + 12
    && (Math.abs(point.y - frame.y) < 12 || Math.abs(point.y - frame.y - frame.height) < 12);
  for (const part of [0.5, 0.4, 0.6, 0.3, 0.7]) {
    const point = path.getPointAtLength(length * part);
    if (!near(point)) return point;
  }
  return path.getPointAtLength(length / 2);
}

// The sign of a new or a removed line: a square of 14 × 14 points with the
// sign in its middle.
function addSign(line, text, frame) {
  const point = signPoint(line.querySelector('.path'), frame);
  line.appendChild(svgElement('g', { class: 'sign', 'aria-hidden': 'true' }, [
    svgElement('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgElement('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

// The marks of the change view. `frame` is the frame that the view draws
// (in the coordinates of the picture), or null.
function paintChange(svg, marks, frame) {
  clearMarks(svg);
  for (const box of svg.querySelectorAll('.box')) {
    const mark = box.classList.contains('open-part') ? marks.open : marks.boxes.get(box.dataset.part);
    if (mark) markBox(box, { classes: [mark.cls], word: mark.word, stale: mark.stale });
  }
  const marked = [];
  for (const line of svg.querySelectorAll('.line')) {
    const change = marks.lines.get(lineKey(line.dataset.from, line.dataset.to));
    if (change !== 'new' && change !== 'removed') continue;
    line.classList.add('marked', change === 'new' ? 'm-new' : 'm-removed');
    addSign(line, change === 'new' ? '+' : '−', frame);
    marked.push(line);
  }
  raiseLines(marked);
}

// The marks of the impact view for the selected part; `impact` is the
// result of the walk, or null with no selected part.
function paintImpact(svg, impact) {
  clearMarks(svg);
  if (impact === null) return;
  svg.classList.add('has-focus');
  for (const box of svg.querySelectorAll('.box')) {
    const name = box.dataset.part;
    const mark = box.classList.contains('open-part') ? null : impact.boxes.get(name);
    if (mark) {
      markBox(box, {
        classes: [mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect'],
        word: impactWord(mark),
        stale: false,
      });
    } else if (impact.seeds.has(name) || box.classList.contains('open-part')) {
      box.classList.add('seed');
    } else {
      box.classList.add('dim');
    }
  }
  const marked = [];
  for (const line of svg.querySelectorAll('.line')) {
    const mark = impact.lines.get(lineKey(line.dataset.from, line.dataset.to));
    if (!mark) continue;
    line.classList.add('marked', mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect');
    marked.push(line);
  }
  raiseLines(marked.filter((line) => line.classList.contains('indirect')));
  raiseLines(marked.filter((line) => line.classList.contains('direct')));
}
