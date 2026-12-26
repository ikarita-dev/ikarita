// Where the boxes and the lines of the picture are, for the way of a request
// to a change (36a). It is a part of `/why.js`.

const NO_LINE = 'no line here';
function placeOf(box) {
  const { e: x, f: y } = box.transform.baseVal.consolidate().matrix;
  const { width, height } = box.querySelector('.shape').getBBox();
  return { x, y, right: x + width, end: y + height };
}

// One line of a column that several boxes share: where it starts, its
// upright part, and its arrows. Null for the line of the request.
function sharedLine(group) {
  const starts = [...group.querySelector('.path').getAttribute('d').matchAll(/M([\d.]+) ([\d.]+)H([\d.]+)/g)].map((found) => found.slice(1).map(Number));
  if (starts.length === 0) return null;
  const [[, , middle]] = starts;
  const heads = [...group.querySelectorAll('.head')].map((node) => ({ node, tip: tipOf(node) }));
  return { group, middle, from: starts.filter(([x]) => x !== middle).map(([x, y]) => [x, y]), heads };
}
const isAt = (box, y) => box.y <= y && y <= box.end;
const startsAt = (box, [x, y]) => Math.abs(box.x - x) < 4 && isAt(box, y);
const endsAt = (box, [x, y]) => Math.abs(box.right - x) < 4 && isAt(box, y);
const tipOf = (head) => head.getAttribute('d').match(/[\d.]+/g).slice(0, 2).map(Number);
