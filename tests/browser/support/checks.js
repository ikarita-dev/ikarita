// The checks of one combination of the automatic check of the page (12g,
// "The automatic check of the page", 3 to 6). `inPage` runs inside the page
// with `page.evaluate`, so it uses nothing from outside its own body. It
// gives one text for each problem.

function inPage() {
  const problems = [];
  const stage = document.getElementById('stage');
  const stageBox = stage.getBoundingClientRect();
  const shown = (node) => node.getClientRects().length > 0 && getComputedStyle(node).visibility !== 'hidden';
  const name = (node) => {
    const box = node.closest && node.closest('.box');
    const where = box ? `box ${box.dataset.part}` : (node.id ? `#${node.id}` : node.className && node.className.baseVal === undefined ? `.${String(node.className).split(' ')[0]}` : node.tagName);
    return `${where} "${(node.textContent || '').trim().slice(0, 40)}"`;
  };
  // The shape without its border: Firefox gives a rectangle that adds up to
  // four times the border that it draws, so two near rows seem to overlap.
  const drawn = (shape) => {
    const [own, to] = [shape.getBBox(), shape.getScreenCTM()];
    const [left, top] = [own.x * to.a + to.e, own.y * to.d + to.f];
    return { left, top, right: left + own.width * to.a, bottom: top + own.height * to.d };
  };
  const boxes = [...document.querySelectorAll('#map .box')];

  // 3. No box overlaps another box or the box of the open part. A box can be
  // completely in the frame of an open folder (33a).
  const shapes = boxes.map((box) => ({ part: box.dataset.part, frame: box.classList.contains('open-folder'), r: drawn(box.querySelector('.shape')) }));
  for (let i = 0; i < shapes.length; i += 1) {
    for (let j = i + 1; j < shapes.length; j += 1) {
      const [a, b] = [shapes[i].r, shapes[j].r];
      const x = Math.min(a.right, b.right) - Math.max(a.left, b.left);
      const y = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
      const isIn = (item, r, s) => item.frame && s.left > r.left && s.right < r.right && s.top > r.top && s.bottom < r.bottom;
      if (isIn(shapes[i], a, b) || isIn(shapes[j], b, a)) continue;
      if (x > 0.5 && y > 0.5) problems.push(`3: box ${shapes[i].part} overlaps box ${shapes[j].part}`);
    }
  }

  // 4. No text of a box is cut without its `…`: each line fits in the box;
  // a label or a word of a mark that is cut has the ellipsis; the summary
  // that is cut is clamped (the browser draws its `…`); on line 1 of a box
  // with a mark, the kind word and a chip show only whole; the count of
  // the parts inside is never cut.
  for (const box of boxes) {
    const text = box.querySelector('.text');
    const t = text.getBoundingClientRect();
    const slack = 0.5 * (t.height / text.offsetHeight || 1);
    for (const line of text.children) {
      if (!shown(line)) continue;
      const r = line.getBoundingClientRect();
      if (r.bottom > t.bottom + slack || r.right > t.right + slack) problems.push(`4: a line goes out of ${name(line)}`);
      const style = getComputedStyle(line);
      if (line.scrollWidth > line.clientWidth + 1 && style.textOverflow !== 'ellipsis' && !line.classList.contains('l1') && !line.classList.contains('l4')) {
        problems.push(`4: cut with no … in ${name(line)}`);
      }
      if (line.scrollHeight > line.clientHeight + 1 && style.webkitLineClamp === 'none' && line.classList.contains('summary')) {
        problems.push(`4: the summary is cut with no … in ${name(line)}`);
      }
    }
    // An open folder and a small box have one line, not the lines of a box.
    const l1 = text.querySelector('.l1');
    if (!l1) continue;
    const r1 = l1.getBoundingClientRect();
    for (const item of l1.children) {
      if (!shown(item)) continue;
      const r = item.getBoundingClientRect();
      const hiddenBelow = r.top >= r1.bottom - slack;
      if (item.classList.contains('mark-word')) {
        if (r.right > r1.right + slack) problems.push(`4: the word of the mark is wider than line 1 in ${name(item)}`);
        if (item.scrollWidth > item.clientWidth + 1 && getComputedStyle(item).textOverflow !== 'ellipsis') problems.push(`4: the word of the mark is cut with no … in ${name(item)}`);
      } else if (box.classList.contains('marked') && !hiddenBelow && (r.right > r1.right + slack || r.bottom > r1.bottom + slack)) {
        problems.push(`4: a word of line 1 shows cut on a box with a mark: ${name(item)}`);
      }
    }
    for (const end of text.querySelectorAll('.count, .inside')) {
      const r = end.getBoundingClientRect();
      if (r.right > t.right + slack || end.scrollWidth > end.clientWidth + 1) problems.push(`4: the count is cut in ${name(end)}`);
    }
  }
  // No text of the bar, the path, the tree or the card goes out of its
  // control: a block that holds more than its width is cut with `…`.
  const blockOf = (node) => {
    let at = node;
    while (at && getComputedStyle(at).display.startsWith('inline') && !getComputedStyle(at).display.startsWith('inline-')) at = at.parentElement;
    return at;
  };
  const texts = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    if (walker.currentNode.textContent.trim() !== '' && walker.currentNode.parentElement) texts.push(walker.currentNode.parentElement);
  }
  const owners = [...new Set(texts)].filter((node) => shown(node) && !node.closest('noscript, title, script, style, #live'));
  for (const node of owners) {
    if (!node.closest('.bar, #path, #aside, .card')) continue;
    const block = blockOf(node);
    if (block && block.scrollWidth > block.clientWidth + 1 && getComputedStyle(block).textOverflow !== 'ellipsis'
      && getComputedStyle(block).overflowX !== 'auto') {
      problems.push(`4: the text goes out of its control: ${name(block)}`);
    }
  }

  // 5. Each text has the contrast of 12c on its real background: 4.5 to 1
  // or more; a sign that is hidden from assistive technology (a chevron,
  // the sign of a line) is a sign, with 3 to 1 or more. The text of a
  // dimmed box of the impact view is not measured (its dim is its
  // meaning, 12c), nor a text under an ancestor with an opacity below 1
  // (a line at its strength).
  const parse = (value) => {
    let m = /^rgba?\(([^)]+)\)$/.exec(value);
    if (m) {
      const n = m[1].split(/[\s,/]+/).filter(Boolean).map(Number);
      return [n[0] / 255, n[1] / 255, n[2] / 255, n.length > 3 ? n[3] : 1];
    }
    m = /^color\(srgb ([^)]+)\)$/.exec(value);
    if (m) {
      const n = m[1].split(/[\s/]+/).filter(Boolean).map(Number);
      return [n[0], n[1], n[2], n.length > 3 ? n[3] : 1];
    }
    return null;
  };
  const over = (top, under) => {
    const a = top[3];
    return [0, 1, 2].map((i) => top[i] * a + under[i] * (1 - a)).concat(1);
  };
  const lum = (c) => {
    const ch = c.slice(0, 3).map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2];
  };
  // The layers of backgrounds from the node up, until an opaque one; the
  // text of a box lies on the fill of its shape, and the sign of a line on
  // its square. The head of the frame has no shape: it lies on the stage.
  const background = (node) => {
    const layers = [];
    let at = node;
    while (at) {
      const shape = at.tagName === 'text' && at.parentNode.classList.contains('sign') ? at.parentNode.querySelector('rect')
        : at.tagName === 'foreignObject' && at.parentNode.querySelector('.shape');
      if (shape) {
        // The stage shows through a quiet box and through an open folder.
        const fill = parse(getComputedStyle(shape).fill);
        if (fill) layers.push(fill);
        if (fill && fill[3] >= 1) break;
      }
      const color = parse(getComputedStyle(at).backgroundColor);
      if (color && color[3] > 0) layers.push(color);
      if (color && color[3] >= 1) break;
      at = at.parentElement;
    }
    return layers.reverse().reduce((under, layer) => over(layer, under), [1, 1, 1, 1]);
  };
  const faded = (node) => {
    for (let at = node; at; at = at.parentElement) {
      if (Number(getComputedStyle(at).opacity) < 1) return true;
    }
    return false;
  };
  for (const node of owners) {
    if (node.closest('.box.dim') || faded(node)) continue;
    const style = getComputedStyle(node);
    const ink = parse(node instanceof SVGElement ? style.fill : style.color);
    if (!ink) continue;
    const under = background(node);
    const fg = over(ink, under);
    const [a, b] = [lum(fg), lum(under)].sort((x, y) => y - x);
    const ratio = (a + 0.05) / (b + 0.05);
    const least = node.closest('[aria-hidden="true"]') ? 3 : 4.5;
    if (ratio < least) problems.push(`5: contrast ${ratio.toFixed(2)} for ${name(node)} (${style.color} on ${under.map((v) => Math.round(v * 255)).join(',')})`);
  }

  // 6. The card opens on the selected part, lies inside the stage, and the
  // selected box is not under it when the box fits beside the card.
  const selected = document.querySelector('#map .box.selected');
  const card = document.querySelector('.card');
  if (selected) {
    if (!card || card.hidden) problems.push('6: no card for the selected part');
    else {
      const c = card.getBoundingClientRect();
      if (c.left < stageBox.left - 0.5 || c.right > stageBox.right + 0.5 || c.top < stageBox.top - 0.5 || c.bottom > stageBox.bottom + 0.5) {
        problems.push('6: the card is not inside the stage');
      }
      const label = card.getAttribute('aria-label');
      // The path box of an open folder shows its label without the `/` (20b),
      // and a box can show a longer path than the name of its part (33a).
      const shown = selected.querySelector('.label').textContent.replace(/\/$/, '');
      const named = label.replace(/^Card of /, '').replace(/\/$/, '');
      // The App whose picture is the one of the repository has its name in
      // the head: its path box has the name of the repository (D1085).
      const inHead = selected.matches('.path-box') && document.querySelector('#map .frame-head').textContent.includes(named);
      if (!inHead && shown !== named && !shown.endsWith(`/${named}`) && !shown.startsWith(`${named}/`) && shown.replace(/\.\w+$/, '') !== named) problems.push(`6: the card is ${label}`);
      const s = selected.querySelector('.shape').getBoundingClientRect();
      const limit = stageBox.left + stage.clientWidth - (card.offsetWidth + 12) - 16;
      const fits = s.width <= limit - stageBox.left - 16;
      const under = Math.min(s.right, c.right) - Math.max(s.left, c.left) > 0.5 && Math.min(s.bottom, c.bottom) - Math.max(s.top, c.top) > 0.5;
      if (fits && under) problems.push(`6: the selected box ${selected.dataset.part} is under the card`);
    }
  } else if (card && !card.hidden) {
    problems.push('6: a card with no selected part');
  }
  return problems;
}

// The second part of check 6 (12g; 12b, "The fit"; D331): after a fit
// with the small card, the selected box is not under the card, no box is
// under the line of facts, and the head of the frame starts in the stage.
// The card keeps the zoom, so other boxes can be under the card. It runs
// inside the page after a click on `Fit`.
function afterFit() {
  const problems = [];
  const card = document.querySelector('.card');
  if (!card || card.hidden || card.classList.contains('large')) return ['6: no small card at the fit'];
  const facts = document.getElementById('facts');
  const covers = [['the card', card.getBoundingClientRect()]];
  if (facts && facts.getClientRects().length > 0) covers.push(['the line of facts', facts.getBoundingClientRect()]);
  // An open folder can be as wide as the picture: no fit shows all of it
  // beside the card.
  const room = card.getBoundingClientRect().left - document.getElementById('stage').getBoundingClientRect().left - 32;
  for (const box of document.querySelectorAll('#map .box')) {
    const s = box.querySelector('.shape').getBoundingClientRect();
    for (const [what, c] of covers) {
      if (what === 'the card' && (!box.classList.contains('selected') || (box.matches('.open-folder') && s.width > room))) continue;
      const x = Math.min(s.right, c.right) - Math.max(s.left, c.left);
      const y = Math.min(s.bottom, c.bottom) - Math.max(s.top, c.top);
      if (x > 0.5 && y > 0.5) problems.push(`6: after a fit, box ${box.dataset.part} is under ${what}`);
    }
  }
  // The head stays in the stage, but never past the right side of its frame
  // (12b): a wide box outside that is selected can push the frame out.
  const head = document.querySelector('#map .frame-head .text');
  const place = head && head.closest('.frame-head');
  const atEnd = place && Number(place.dataset.at.split(' ')[2]) <= Number(/translate\(([-\d.]+)/.exec(place.getAttribute('transform'))[1]) + 0.01;
  const stage = document.getElementById('stage').getBoundingClientRect();
  if (head && !atEnd && head.getBoundingClientRect().left < stage.left - 0.5) problems.push('6: after a fit, the head of the frame is cut at the left side of the stage');
  return problems;
}

module.exports = { inPage, afterFit };
