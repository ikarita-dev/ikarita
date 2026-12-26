// The marks on the drawing (12c): classes on a box or a line, the word
// of a box, the sign of a new or removed line. The style has the colours.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'seed', 'stale', 'by-rows'];

function clearMarks(svg) {
  svg.classList.remove('has-focus', 'many-marks', 'shows-way', 'shows-commit');
  for (const node of svg.querySelectorAll('.box, .line, .frame')) node.classList.remove(...MARK_CLASSES);
  for (const word of svg.querySelectorAll('.mark-word, .stale-word')) {
    word.hidden = true;
    word.textContent = '';
  }
  // Only the signs of the lines: the button `<n> inside ›` has a sign too.
  for (const sign of svg.querySelectorAll('.line > .sign')) sign.remove();
  for (const count of svg.querySelectorAll('.route-count')) count.remove();
  for (const box of svg.querySelectorAll('.box')) {
    box.classList.remove('counted');
    sayBox(box, '');
  }
}

// The words of a box for a screen reader and in its tooltip.
function sayBox(box, words) {
  box.setAttribute('aria-label', box.dataset.label + words);
  const title = box.querySelector(':scope > title');
  if (title) title.textContent = box.dataset.label + words;
}

// The number of the routes to check: at the end of a small box, else at the
// bottom left, else after the words of the mark.
function countBox(box, words) {
  const node = element('span', 'route-count', words);
  const short = words.includes(' of ') ? plural(parseInt(words, 10), 'route', 'routes') : words;
  const [small, badges] = ['.item-line', '.badges'].map((cls) => box.querySelector(cls));
  if (small) small.append(node);
  else if (badges) {
    badges.prepend(node);
    // Beside the button of a large folder: `208 routes`, never a cut number.
    if (node.offsetWidth > badges.clientWidth) node.textContent = short;
  }
  else box.querySelector('.mark-word').after(node);
  box.classList.add('counted');
  // In the place of the number of URLs, beside the button and `for ...`.
  const line = node.closest('.flow .l1');
  if (line && line.scrollWidth > line.clientWidth) node.textContent = short;
  sayBox(box, `${box.getAttribute('aria-label').slice(box.dataset.label.length)}, ${words}`);
}

// `mark` is { classes, word, quiet, way, stale }; a quiet one shows its
// sign only.
function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  const word = box.querySelector('.mark-word');
  // A path box, an open folder and a small box show the sign of the mark
  // (20b, D789): the name needs the room. The frame takes its colour.
  const path = box.classList.contains('path-box');
  word.textContent = path || mark.quiet || box.matches('.item:not(.quiet-box), .station') ? mark.word[0] : mark.word;
  word.dataset.word = mark.word;
  if (path) box.ownerSVGElement.querySelector('.frame').classList.add('marked', ...mark.classes);
  word.hidden = false;
  if (mark.stale) {
    box.classList.add('stale');
    const stale = box.querySelector('.stale-word');
    stale.textContent = NOT_UPDATED;
    stale.hidden = false;
  }
  sayBox(box, `, ${mark.word}${mark.way ? `: ${mark.way}` : ''}${mark.stale ? `, ${NOT_UPDATED}` : ''}`);
}

// The first of 0.5, 0.4, 0.6, 0.3, 0.7 of the length of the line not
// within 12 points of the frame top or bottom (12c).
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

// A square of 14 × 14 points with the sign in its middle.
function addSign(line, text, frame) {
  const point = signPoint(line.querySelector('.path'), frame);
  line.appendChild(svgElement('g', { class: 'sign', 'aria-hidden': 'true' }, [
    svgElement('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgElement('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

// True when other lines, to or from the rows of an open folder, show each
// relation of this quiet line.
function isShownByRows({ dataset: { from, to } }, lines, parts, relations) {
  const within = (a, b, line) => isIn(parts, a, line.from) && isIn(parts, b, line.to);
  const inner = lines.map((line) => line.dataset).filter((line) => (line.from !== from || line.to !== to) && within(line.from, line.to, { from, to }));
  const own = inner.length > 0 ? relations.filter((item) => within(item.from, item.to, { from, to })) : [];
  return own.length > 0 && own.every((item) => inner.some((line) => within(item.from, item.to, line)));
}

// `frame` is the frame that the view draws, or null.
function paintChange(svg, marks, frame, parts, relations) {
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
  const twice = marked.filter((line) => line.matches('.quiet-line') && isShownByRows(line, marked, parts, relations));
  for (const line of twice) line.classList.add('by-rows');
  svg.classList.toggle('many-marks', marked.length - twice.length > FULL_LINES);
  raiseLines(marked);
}

// `impact` is null with no selected part.
function paintImpact(svg, impact) {
  clearMarks(svg);
  if (impact === null) return;
  svg.classList.add('has-focus');
  const classes = (mark) => [mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect'];
  const labels = new Map([...svg.querySelectorAll('.box')].map((box) => [box.dataset.part, (box.querySelector('.label') || box).textContent]));
  for (const box of svg.querySelectorAll('.box')) {
    const name = box.dataset.part;
    const mark = box.classList.contains('open-part') ? null : impact.boxes.get(name);
    if (mark) {
      markBox(box, {
        classes: classes(mark),
        word: impactWord(mark),
        quiet: !mark.direct,
        way: !mark.direct && wayWords(impact, name, (part) => labels.get(part)),
        stale: false,
      });
    } else if (impact.seeds.has(name) || box.classList.contains('open-part')) {
      box.classList.add('seed');
    } else if (!impact.inside.has(name)) {
      box.classList.add('dim');
    }
  }
  const marked = [];
  for (const line of svg.querySelectorAll('.line')) {
    const mark = impact.lines.get(lineKey(line.dataset.from, line.dataset.to));
    if (!mark) continue;
    line.classList.add('marked', ...classes(mark));
    marked.push(line);
  }
  raiseLines(marked.filter((line) => line.classList.contains('indirect')));
  const direct = marked.filter((line) => line.classList.contains('direct'));
  svg.classList.toggle('many-marks', impact.seeds.size > 1 && direct.length > FULL_LINES);
  raiseLines(direct);
}
