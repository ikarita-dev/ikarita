// The marks of the views (12c): the change data of the tool (07c), and
// the walk of 07d in the impact view. No DOM code.

// The change marks: the class, the sign and the word (12c, "The marks").
const CHANGE_MARKS = {
  new: { cls: 'm-new', word: '+ new' },
  changed: { cls: 'm-changed', word: '~ changed' },
  removed: { cls: 'm-removed', word: '− removed' },
  'may-be-affected': { cls: 'm-affected', word: '! may be affected' },
};
const CHANGED_INSIDE = '~ changed inside';
const NOT_UPDATED = 'description not updated';

// The counts of the change view: the key of `counts`, the class, the sign
// and the word (12c, "The change view").
const SUMMARY = [
  ['new', 'm-new', '+', 'new'],
  ['changed', 'm-changed', '~', 'changed'],
  ['removed', 'm-removed', '−', 'removed'],
  ['mayBeAffected', 'm-affected', '!', 'may be affected'],
];

// The impact marks (12c, "The impact view").
const USED_BY = '▲ used by';
const USES = '▼ uses';

// Null with no change data.
function readChange(data) {
  if (!data.change) return null;
  const parts = new Map(data.change.parts.map((item) => [item.part, item]));
  const levels = new Map(data.change.levels.map((item) => [item.open === null ? '' : item.open, item]));
  return {
    part: (name) => parts.get(name) || null,
    level: (open) => levels.get(open === null ? '' : open) || null,
    removedParts: data.change.removedParts,
  };
}

// { cls, word, stale }, or null.
function changeMark(change, levelChange, name) {
  const box = levelChange ? levelChange.boxes.find((item) => item.part === name) : null;
  if (!box || !CHANGE_MARKS[box.mark]) return null;
  const mark = { ...CHANGE_MARKS[box.mark], stale: false };
  const part = change.part(name);
  // A folder changes only inside (20a).
  if (box.mark === 'changed' && (part ? part.change !== 'changed' : name.startsWith('dir:'))) mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part && part.descriptionNotUpdated) mark.stale = true;
  return mark;
}

// The level where the open part is a box: of its parent, else up to
// level 1 (12c).
function levelAbove(name, parts, levels) {
  const self = parts.get(name);
  let parent = self ? self.parent : null;
  for (;;) {
    const level = levels.get(parent === null ? '' : parent);
    if (level && level.places.boxes.some((place) => place.part === name)) return level;
    if (parent === null) return null;
    const part = parts.get(parent);
    parent = part ? part.parent : null;
  }
}

// The marks of the change view on one level, with the mark of the box of
// the open part.
function changeMarks(change, level, parts, levels) {
  const boxes = new Map();
  const lines = new Map();
  const result = { boxes, lines, open: null };
  if (!change) return result;
  const here = change.level(level.data.open);
  for (const place of level.places.boxes) {
    const mark = changeMark(change, here, place.part);
    if (mark) boxes.set(place.part, mark);
  }
  for (const line of here ? here.lines : []) lines.set(lineKey(line.from, line.to), line.change);
  const open = level.data.open;
  if (open !== null) {
    const above = levelAbove(open, parts, levels);
    if (above) result.open = changeMark(change, change.level(above.data.open), open);
  }
  return result;
}

// The depth of each part that the lines reach from the seeds, forward
// (uses) or back (used by); without the seeds (07d).
function walkFrom(seeds, lines, forward) {
  const depth = new Map(seeds.map((name) => [name, 0]));
  let front = seeds;
  while (front.length > 0) {
    const next = [];
    const reached = new Set(front);
    for (const line of lines) {
      const [a, b] = forward ? [line.from, line.to] : [line.to, line.from];
      if (reached.has(a) && !depth.has(b)) {
        depth.set(b, depth.get(a) + 1);
        next.push(b);
      }
    }
    front = next;
  }
  for (const name of seeds) depth.delete(name);
  return depth;
}

// The marks of the impact view on one level (07d), or null; a mark is
// { uses, direct } (12c).
function impactMarks(level, selected) {
  const places = level.places;
  const now = places.boxes.filter((place) => !place.changeOnly);
  let seeds;
  if (selected !== null && selected === level.data.open) {
    seeds = now.filter((place) => !place.band.endsWith('level') && !(places.request && place.band !== 'code'))
      .map((place) => place.part);
  } else if (now.some((place) => place.part === selected)) {
    seeds = [selected];
  } else {
    return null;
  }
  const lines = places.lines.filter((place) => !place.removed);
  const uses = walkFrom(seeds, lines, true);
  const usedBy = walkFrom(seeds, lines, false);
  const boxes = new Map();
  for (const [name, d] of uses) boxes.set(name, { uses: true, direct: d === 1 });
  for (const [name, d] of usedBy) {
    const other = boxes.get(name);
    // In both walks: the direct one, else "used by" (07d).
    if (other && other.direct && d > 1) continue;
    boxes.set(name, { uses: false, direct: d === 1 });
  }
  const own = new Set(seeds);
  const marks = new Map();
  for (const line of lines) {
    let mark = null;
    if (own.has(line.from) && own.has(line.to)) mark = null;
    else if (own.has(line.from)) mark = { uses: true, direct: true };
    else if (own.has(line.to)) mark = { uses: false, direct: true };
    else if (usedBy.has(line.from) && usedBy.has(line.to)) mark = { uses: false, direct: false };
    else if (uses.has(line.from) && uses.has(line.to)) mark = { uses: true, direct: false };
    if (mark) marks.set(lineKey(line.from, line.to), mark);
  }
  return { seeds: own, boxes, lines: marks, usedBy: usedBy.size, uses: uses.size };
}

// The word of an impact mark on a box: `▲ used by · direct`.
function impactWord(mark) {
  return `${mark.uses ? USES : USED_BY} · ${mark.direct ? 'direct' : 'indirect'}`;
}

// The words of the compared point (13a, "The words"), from `compared` and
// `uncommitted` of the snapshot (14a).
function comparedWords(compared, uncommitted) {
  const short = compared.commit ? compared.commit.slice(0, 7) : '';
  const nothing = {
    'first-commit': 'Nothing to compare: HEAD is the first commit.',
    shallow: 'Nothing to compare: the parent of HEAD is not in this clone (a shallow clone).',
    'no-commit': 'Nothing to compare: the repository has no commit yet.',
  }[compared.case];
  if (nothing) return nothing;
  const words = {
    look: `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`,
    parent: `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`,
    since: `Compared with ${short} (--since ${compared.since}).`,
  }[compared.case];
  if (!words) return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  return uncommitted ? words + ' The map of now includes changes that are not committed.' : words;
}

// The tooltip: the full commit and the time.
function comparedTitle(compared) {
  if (!compared.commit) return '';
  return compared.time ? `${compared.commit} · ${compared.time}` : compared.commit;
}
