// The data inside the page (12a, "The data inside the page"): the
// snapshot in its block, and the page of an error when it cannot be read.

// The versions of the documents that this view knows (14a).
const SNAPSHOT_VERSION = 21;
const MAP_FORMAT = 10;

// The pictures of a level: the first one, the one of the view Change, and
// the two with each helper (33a, 33c).
const picturesOf = (level) => [level, level.change, level.full, level.full?.change].filter(Boolean);

// The level of the first picture.
const firstLevel = ({ levels, homeOpen }) => levels.find((level) => level.open === homeOpen);

// Makes the levels complete (14a, "The levels"): a part is its number in
// `now.parts`, a line is a list, a box or a line that an earlier picture of
// the level has is its number there, and a picture has only what is not the
// same in the first one. A number with no item behind it stops the page:
// half a picture would be false.
function readLevels({ now, levels }, some = levels) {
  const name = (at) => (typeof at === 'number' ? now.parts[at].name : at);
  for (const level of some) {
    const once = (make) => {
      const seen = [];
      const known = (at) => {
        if (!seen[at]) throw new Error();
        return seen[at];
      };
      return (list) => list.map((item) => known(typeof item === 'number' ? item : seen.push(make(item, known)) - 1));
    };
    const read = {
      parts: (list) => list.map(name),
      boxes: once((item, known) => (item.length ? { ...known(item[0]), x: item[1], y: item[2] } : { ...item, part: name(item.part) })),
      lines: once(([from, to, direct, insideCount, kind, path, x, y, word]) => ({
        from: name(from), to: name(to), direct, insideCount, path, word, arrow: { x, y, direction: ['up', 'right', 'down', 'left'][kind & 3] },
        quiet: kind & 4, removed: kind & 8, exact: !(kind & 16),
      })),
    };
    for (const own of picturesOf(level)) {
      for (const key in read) if (own[key] || own === level) own[key] = read[key](own[key]);
      if (own !== level) Object.assign(own, { ...(own === level.full?.change ? level.full : level), ...own, change: own.change, full: null });
    }
  }
}

// The view knows `snapshot` and `now.format` (14a, "The encoding"; 14e,
// step 5), and can read the first picture; `readRest` reads the others.
function knownSnapshot(data) {
  const known = data?.snapshot === SNAPSHOT_VERSION && data.now?.format === MAP_FORMAT;
  if (known) readLevels(data, [firstLevel(data)]);
  return known;
}

// The text of the snapshot, which `Share` sends: the block, or its text
// after a Save (29c). The content policy refuses a write into the block.
let savedData = null;
function dataText() {
  return savedData || byId('{{NAME}}-data').textContent;
}

// Null when the block cannot be parsed or has a version that this view
// does not know.
function readData() {
  const block = byId('{{NAME}}-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch {
    return null;
  }
}

// The page of an error (12a): the message fills the stage.
function showError(message) {
  byId('main').classList.remove('no-aside');
  byId('aside').hidden = false;
  byId('note').hidden = true;
  // The attribute, not the property: an SVG element has no `hidden`.
  for (const id of ['map', 'facts', 'size', 'parts', 'path', 'views', 'share']) {
    put(byId(id), 'hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  put(box, 'role', 'alert');
  byId('stage').appendChild(box);
}

const showUnread = () => showError('The data in this page cannot be read. Run "{{NAME}} open" again.');

// The map, or the page of an error. Each page but a shared link has a
// data block, also the live map of the site (16a).
function startData() {
  const data = readData();
  if (data === null) showUnread();
  else startMap(data);
}
