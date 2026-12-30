// The marks on the drawing (12c): classes on a box or a line, the word
// of a box, the sign of a new or removed line. The style has the colours.
// Then the words of the change view and of the impact view in the note.

const MARK_CLASSES = ['marked', 'm-new', 'm-changed', 'm-removed', 'm-affected',
  'i-usedby', 'i-uses', 'direct', 'indirect', 'dim', 'stale', 'by-rows'];

function clearMarks(svg) {
  svg.classList.remove('has-focus', 'many-marks', 'shows-way', 'shows-commit');
  for (const node of nodes(svg, '.box, .line, .frame, .line-word')) node.classList.remove(...MARK_CLASSES);
  // Only the signs of the lines: the button `<n> inside ›` has a sign too.
  for (const node of nodes(svg, '.mark-word, .stale-word, .line > .sign, .route-count')) node.remove();
  for (const box of nodes(svg, '.box')) {
    flag(box, 'counted', false);
    sayBox(box, '');
  }
}

// The words of a box for a screen reader and in its tooltip.
function sayBox(box, words) {
  put(box, 'aria-label', box.dataset.label + words);
  const title = pick(box, ':scope > title');
  if (title) title.textContent = box.dataset.label + words;
}

// The number of the routes to check: at the end of a small box, else at the
// bottom left, else after the words of the mark.
function countBox(box, words) {
  const node = span('route-count', words);
  const short = words.includes(' of ') ? plural(parseInt(words, 10), 'route', 'routes') : words;
  const [small, badges] = ['.item-line', '.badges'].map((cls) => pick(box, cls));
  if (small) small.append(node);
  else if (badges) {
    badges.prepend(node);
    // Beside the button of a large folder: `208 routes`, never a cut number.
    if (node.offsetWidth > badges.clientWidth) node.textContent = short;
  }
  else {
    const mark = pick(box, '.mark-word');
    if (mark) mark.after(node);
    else pick(box, '.l1').prepend(node);
  }
  flag(box, 'counted');
  // In the place of the number of URLs, beside the button and `for ...`.
  const line = node.closest('.flow .l1');
  if (line && line.scrollWidth > line.clientWidth) node.textContent = short;
  sayBox(box, `${box.getAttribute('aria-label').slice(box.dataset.label.length)}, ${words}`);
}

// `mark` is { classes, word, quiet, way, stale }; a quiet one shows its
// sign only. Its words come into the box here, so the first picture has no
// empty ones (12g): after the name of an item, else first on line 1, and
// "description not updated" under the description or the name.
function markBox(box, mark) {
  box.classList.add('marked', ...mark.classes);
  // A path box, an open folder and a small box show the sign of the mark
  // (20b, D789): the name needs the room. The frame takes its colour.
  const path = box.matches('.path-box');
  const word = span('mark-word', path || mark.quiet || box.matches('.item:not(.quiet-box), .station') ? mark.word[0] : mark.word, { 'data-word': mark.word });
  const item = box.matches('.item');
  if (item) pick(box, '.label').after(word);
  else pick(box, '.l1').prepend(word);
  if (path) pick(box.ownerSVGElement, '.frame').classList.add('marked', ...mark.classes);
  if (mark.stale) {
    flag(box, 'stale');
    (item ? word : pick(box, '.flow div.label, .summary') || pick(box, '.text').lastChild).after(span('stale-word', NOT_UPDATED));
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
  const at = (part) => path.getPointAtLength(length * part);
  return at([0.5, 0.4, 0.6, 0.3, 0.7].find((part) => !near(at(part))) ?? 0.5);
}

// A square of 14 × 14 points with the sign in its middle.
function addSign(line, text, frame) {
  const point = signPoint(pick(line, '.path'), frame);
  line.append(svgNode('g', { class: 'sign', ...UNSAID }, [
    svgNode('rect', { x: point.x - 7, y: point.y - 7, width: 14, height: 14 }),
    svgNode('text', { x: point.x, y: point.y + 4 }, text),
  ]));
}

// True when the lines of the rows of an open folder show each relation.
function isShownByRows({ dataset: own }, lines, parts, relations) {
  const inner = lines.map((line) => line.dataset).filter((line) => line !== own && isWithin(parts, line, own));
  return inner.length > 0 && relations.every((item) => !isWithin(parts, item, own) || inner.some((line) => isWithin(parts, item, line)));
}

// `frame` is the frame that the view draws, or null.
function paintChange(svg, marks, frame, parts, relations) {
  clearMarks(svg);
  for (const box of nodes(svg, '.box')) {
    const mark = box.matches('.open-part') ? marks.open : marks.boxes.get(box.dataset.part);
    if (mark) markBox(box, { ...mark, classes: [mark.cls] });
  }
  const marked = [];
  for (const line of nodes(svg, '.line')) {
    const change = marks.lines.get(keyOf(line));
    if (change !== 'new' && change !== 'removed') continue;
    line.classList.add('marked', `m-${change}`);
    addSign(line, change === 'new' ? '+' : '−', frame);
    marked.push(line);
  }
  const twice = marked.filter((line) => line.matches('.quiet-line.m-new') && isShownByRows(line, marked, parts, relations));
  for (const line of twice) flag(line, 'by-rows');
  flag(svg, 'many-marks', marked.length - twice.length > FULL_LINES);
  raiseLines(marked);
}

// `impact` is null with no selected part.
function paintImpact(svg, impact) {
  clearMarks(svg);
  if (impact === null) return;
  flag(svg, 'has-focus');
  const classes = (mark) => [mark.uses ? 'i-uses' : 'i-usedby', mark.direct ? 'direct' : 'indirect'];
  for (const box of nodes(svg, '.box:not(.open-part)')) {
    const name = box.dataset.part;
    const mark = impact.boxes.get(impact.folder?.part === name && box.matches('.open-folder') ? impact.folder.walk : name);
    if (mark) {
      markBox(box, {
        classes: classes(mark),
        word: impactWord(mark),
        quiet: !mark.direct,
        way: !mark.direct && wayTo(impact, name).names.map(impact.nameOf).join(' → '),
      });
    } else if (!impact.inside(name)) {
      flag(box, 'dim');
    }
  }
  for (const line of nodes(svg, '.line')) {
    const mark = impact.lines.get(keyOf(line));
    if (mark) line.classList.add('marked', ...classes(mark));
  }
  // The word of a line with no mark.
  for (const word of nodes(svg, '.line-word[data-to]')) flag(word, 'dim', !impact.lines.has(keyOf(word)));
  raiseLines(nodes(svg, '.line.indirect'));
  const direct = nodes(svg, '.line.direct');
  flag(svg, 'many-marks', impact.seeds.size > 1 && direct.length > FULL_LINES);
  raiseLines(direct);
}

// Four counts, then the compared point (12c, D99).
function changeSummary(data, levelChange) {
  const text = comparedWords(data.compared, data.uncommitted);
  const words = span('compared', levelChange ? text.replace(/^C/, 'Boxes in this picture, c') : text);
  // The full commit and the time.
  words.title = dotted([data.compared.commit, data.compared.time]);
  if (!levelChange) return span('summary-line', words);
  const counts = span('tallies', SUMMARY.map((key) => countNode(levelChange.counts, key, levelChange.counts[key] ? 'tally ' : 'tally zero ')));
  return span('summary-line', [counts, words]);
}

// The sentence of the impact view (12c, D187).
function impactLine(label, { usedBy, uses, inside, boxes, folder }, routes) {
  const sign = (cls, text) => span(`impact-sign ${cls}`, text, UNSAID);
  const name = strong(label);
  const [users, needs] = [usedBy, uses].map((walk) => {
    const depths = [...walk].filter(([name]) => boxes.has(name) && !inside(name)).map(([, depth]) => depth);
    const direct = depths.filter((depth) => depth === 1).length;
    return { direct, more: depths.length - direct };
  });
  return span('impact-line', [
    users.direct && !(routes && boxes.has(folder?.walk)) ? [sign('i-usedby', '▲'), ' If you change ', name, `, ${plural(users.direct, 'part that uses it', 'parts that use it')} may break${users.more ? `, and ${users.more} more through them` : ''}.`]
      // The routes reach a file of templates or SQL, and no part does, or only
      // the open folder.
      : routes ? [sign('i-usedby', '▲'), ` ${routes.replace(/approximate$/, '$& routes')} can use a file of `, name, '.'] : ['Nothing in this picture uses ', name, '.'],
    needs.direct ? [' ', sign('i-uses', '▼'), ` It uses ${plural(needs.direct, 'part')}.`] : ' It uses no other part in this picture.',
  ]);
}
