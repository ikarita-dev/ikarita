// The shape of each role (12b; D29, D98, D204): a path and its extra
// line. The second form has cut corners (D215).

function roundedRectangle(w, h, r) {
  return `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}`
    + `H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
}

// { path, extra } of a part; no `extra` for a shape with no extra
// line.
function shapeOf(part, w, h) {
  const cut = part.form === 'cut';
  switch (part.role) {
    case 'app':
      if (cut) return { path: `M12 0H${w - 12}L${w} 12V${h - 12}L${w - 12} ${h}H12L0 ${h - 12}V12Z` };
      return { path: roundedRectangle(w, h, 11) };
    case 'inside':
      if (cut) return { path: `M0 0H${w - 15}L${w} 15V${h}H0Z`, extra: `M${w - 15} 0V15H${w}` };
      return { path: roundedRectangle(w, h, 2.5) };
    case 'outside':
      return { path: `M12 0H${w}L${w - 12} ${h}H0Z` };
    case 'job':
      return { path: `M0 0H${w - 12}L${w} ${h / 2}L${w - 12} ${h}H0Z` };
    default: {
      const r = h < 70 ? 5 : 8;
      return {
        path: `M0 ${r}A${w / 2} ${r} 0 0 1 ${w} ${r}V${h - r}A${w / 2} ${r} 0 0 1 0 ${h - r}Z`,
        extra: `M0 ${r}A${w / 2} ${r} 0 0 0 ${w} ${r}`,
      };
    }
  }
}

// The icon of a part in the tree, 14 × 11 px: the shapes of the boxes,
// small (12d).
function partIcon(part) {
  const key = part.form === 'cut' ? `${part.role}-cut` : part.role;
  const paths = {
    app: [roundedRectangle(14, 11, 3.2)],
    inside: [roundedRectangle(14, 11, 0.6)],
    'app-cut': ['M3 0H11L14 3V8L11 11H3L0 8V3Z'],
    'inside-cut': ['M0 0H10L14 4V11H0Z', 'M10 0V4H14'],
    outside: ['M4 0H14L10 11H0Z'],
    job: ['M0 0H9.5L14 5.5L9.5 11H0Z'],
  }[key] || ['M0 2.4A7 2.4 0 0 1 14 2.4V8.6A7 2.4 0 0 1 0 8.6Z', 'M0 2.4A7 2.4 0 0 0 14 2.4'];
  return svgElement('svg', { class: 'icon', width: 14, height: 11, 'aria-hidden': 'true' },
    paths.map((d, at) => svgElement('path', at ? { class: 'extra', d } : { d })));
}

// The sign and the name of an outside service and a job (D216), and the
// sign of a folder (20b).
const ROLE_SIGNS = {
  outside: ['outside service', ['M4.5 1.5H1V10H9.5V6.5', 'M6.5 1H10V4.5', 'M10 1L5 6']],
  job: ['job', ['M5.5 1A4.5 4.5 0 0 1 5.5 10A4.5 4.5 0 0 1 5.5 1Z', 'M5.5 3V5.5L7.5 7']],
  folder: [null, ['M0.5 1.5H4L5.5 3H10.5V9.5H0.5Z']],
};

function kindNodes(part) {
  const word = element('span', 'kind', part.word);
  // A file of a picture has the role of a folder and no sign.
  const sign = part.word !== 'file' && ROLE_SIGNS[part.role];
  return sign ? [roleSign(part.role, sign[0]), word] : [word];
}

// The kind of a part, then what it makes (12b, 12e).
const kindAndOutputs = (part) => [kindNodes(part), outputWords(part).map((word) => element('span', 'chip', word))];

function roleSign(role, name) {
  const look = name ? { role: 'img', 'aria-label': name } : { 'aria-hidden': 'true' };
  return svgElement('svg', { class: 'role-sign', width: 11, height: 11, ...look },
    [name && svgElement('title', {}, name), ROLE_SIGNS[role][1].map((d) => svgElement('path', { d }))]);
}

// The name of a part for a title and for a screen reader: its word and its
// label, and the name of its role when it has a sign.
function partName(part) {
  // A file of a picture has the role of a folder and no sign.
  const sign = part.word !== 'file' && ROLE_SIGNS[part.role];
  return `${part.word} ${part.label}${sign && sign[0] ? `, ${sign[0]}` : ''}`;
}

// The outline of a box.
const boxShape = ({ width, height }, r = 2.5) => svgElement('path', { class: 'shape', d: roundedRectangle(width, height, r) });

// The arrow head: a triangle with its tip at the arrow point (12b).
function arrowHead(arrow) {
  const { x, y, direction } = arrow;
  if (direction === 'down') return `M${x} ${y}l-4.2 -7.5h8.4Z`;
  if (direction === 'up') return `M${x} ${y}l-4.2 7.5h8.4Z`;
  return `M${x} ${y}l${direction === 'left' ? '' : '-'}7.5 -4.2v8.4Z`;
}
