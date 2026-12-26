// Where the boxes and the lines of the picture are, for the way of a request
// to a change (36a). It is a part of `/why.js`.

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

// The lines of the request that go to the code at these paths, each with its
// box. The plugins of an App have a line of their own: the line into the
// file of the routes is not the way to them.
function arrivalsOf(svg, boxes, folders, paths) {
  const lines = [...svg.querySelectorAll('.request:not(.shared)')].map((line, index) => {
    const tip = tipOf(line.querySelector('.head'));
    return { line, place: [...boxes, ...(index > 0 ? folders : [])].find(({ box }) => startsAt(placeOf(box), tip)) };
  }).filter(({ place }) => place);
  const others = lines.slice(1).filter(({ place }) => paths.some(place.holds));
  const isOther = (path) => others.some(({ place }) => place.holds(path));
  return paths.every(isOther) ? others : [...lines.slice(0, 1), ...others];
}
