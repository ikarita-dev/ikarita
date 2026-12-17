// The marks of the views (12c): which box and which line of a level has
// which mark. The change view takes its marks from the change data that
// the tool calculated (07c); the impact view runs the walk of 07d when the
// reader selects a part. This file holds no DOM code.

// The change marks: the class, the sign and the word (12c, "The marks").
const CHANGE_MARKS = {
  new: { cls: 'm-new', word: '+ new' },
  changed: { cls: 'm-changed', word: '~ changed' },
  removed: { cls: 'm-removed', word: '− removed' },
  'may-be-affected': { cls: 'm-affected', word: '! may be affected' },
};
const CHANGED_INSIDE = '~ changed inside';
const NOT_UPDATED = 'description not updated';

// The summary of the change view: the key of `counts`, the class, the sign
// and the word of each count, in their order (12c, "The change view").
const SUMMARY = [
  ['new', 'm-new', '+', 'new'],
  ['changed', 'm-changed', '~', 'changed'],
  ['removed', 'm-removed', '−', 'removed'],
  ['mayBeAffected', 'm-affected', '!', 'may be affected'],
];

// The impact marks (12c, "The impact view").
const USED_BY = '▲ used by';
const USES = '▼ uses';

// The change data in maps: the change of a part, the change of a level,
// and the removed parts. Null with no change data.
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

// The mark of a part on a level, as { cls, word, stale }, or null.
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

// The level on which the open part is a box: the level of its parent,
// else of the parent of its parent, up to level 1 (12c: the box of the
// open part has the mark of its box on the level above).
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

// The marks of the change view on one level: { boxes, lines, open }, with
// the boxes and the lines by key, and the mark of the box of the open part.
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
// (uses) or against the lines (used by); the seeds are taken out (07d).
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

// The marks of the impact view on one level for the selected part (07d):
// { seeds, boxes, lines, usedBy, uses }, or null when the part is not a
// box of now of the level and not the open part. A mark is { uses,
// direct }; `usedBy` and `uses` count the parts of each walk (12c).
function impactMarks(level, selected) {
  const places = level.places;
  const now = places.boxes.filter((place) => !place.changeOnly);
  let seeds;
  if (selected !== null && selected === level.data.open) {
    seeds = now.filter((place) => place.band === 'code' || place.band === 'store')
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
  let words;
  if (compared.case === 'look') {
    words = `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`;
  } else if (compared.case === 'parent') {
    words = `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`;
  } else if (compared.case === 'since') {
    words = `Compared with ${short} (--since ${compared.since}).`;
  } else if (compared.case === 'first-commit') {
    return 'Nothing to compare: HEAD is the first commit.';
  } else if (compared.case === 'shallow') {
    return 'Nothing to compare: the parent of HEAD is not in this clone (a shallow clone).';
  } else if (compared.case === 'no-commit') {
    return 'Nothing to compare: the repository has no commit yet.';
  } else {
    return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  }
  if (uncommitted) words += ' The map of now includes changes that are not committed.';
  return words;
}

// The tooltip of the words: the full commit and the time of the case.
function comparedTitle(compared) {
  if (!compared.commit) return '';
  return compared.time ? `${compared.commit} · ${compared.time}` : compared.commit;
}
