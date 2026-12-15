// The shape of each kind (12b, "The shape of each kind"): a path in the
// coordinates of the box, and the extra line of the shape. The shape is a
// symbol of the kind (D29, D98).

function roundedRectangle(w, h, r) {
  return `M${r} 0H${w - r}A${r} ${r} 0 0 1 ${w} ${r}V${h - r}A${r} ${r} 0 0 1 ${w - r} ${h}`
    + `H${r}A${r} ${r} 0 0 1 0 ${h - r}V${r}A${r} ${r} 0 0 1 ${r} 0Z`;
}

// { path, extra } of a kind; `extra` is null for a kind with no extra line.
function shapeOf(kind, w, h) {
  if (kind === 'crate') return { path: roundedRectangle(w, h, 11), extra: null };
  if (kind === 'module') return { path: roundedRectangle(w, h, 2.5), extra: null };
  if (kind === 'go-module') {
    return { path: `M12 0H${w - 12}L${w} 12V${h - 12}L${w - 12} ${h}H12L0 ${h - 12}V12Z`, extra: null };
  }
  if (kind === 'go-package') {
    return { path: `M0 0H${w - 15}L${w} 15V${h}H0Z`, extra: `M${w - 15} 0V15H${w}` };
  }
  const r = h < 70 ? 5 : 8;
  return {
    path: `M0 ${r}A${w / 2} ${r} 0 0 1 ${w} ${r}V${h - r}A${w / 2} ${r} 0 0 1 0 ${h - r}Z`,
    extra: `M0 ${r}A${w / 2} ${r} 0 0 0 ${w} ${r}`,
  };
}

// The arrow head: a triangle with its tip at the arrow point (12b).
function arrowHead(arrow) {
  const { x, y, direction } = arrow;
  if (direction === 'down') return `M${x} ${y}l-4.2 -7.5h8.4Z`;
  if (direction === 'up') return `M${x} ${y}l-4.2 7.5h8.4Z`;
  return `M${x} ${y}l-7.5 -4.2v8.4Z`;
}
