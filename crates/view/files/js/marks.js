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

// The keys of `counts` of the change view, in the order of the marks (12c,
// "The change view").
const SUMMARY = ['new', 'changed', 'removed', 'mayBeAffected'];
function countNode(counts, key, cls) {
  const mark = CHANGE_MARKS[key] || CHANGE_MARKS['may-be-affected'];
  return span(cls + mark.cls, mark.word.replace(' ', `${counts[key]} `));
}

// The impact marks (12c, "The impact view").
const USED_BY = '▲ used by';
const USES = '▼ uses';

// { cls, word, stale }, or null.
function changeMark(change, levelChange, name) {
  const box = levelChange?.boxes.find((item) => item.part === name);
  if (!box || !CHANGE_MARKS[box.mark]) return null;
  const mark = { ...CHANGE_MARKS[box.mark] };
  const part = change.part(name);
  // A folder changes only inside (20a).
  if (box.mark === 'changed' && (part ? part.change !== 'changed' : name.startsWith('dir:'))) mark.word = CHANGED_INSIDE;
  if (box.mark !== 'may-be-affected' && part?.descriptionNotUpdated) mark.stale = true;
  return mark;
}

// The level where the open part is a box: of its parent, else up to
// level 1 (12c).
function levelAbove(name, parts, levels) {
  for (let up = name; up !== null;) {
    up = (parts.get(up) || { parent: null }).parent;
    const level = levels.get(up ?? '');
    if (hasPlace(level?.boxes, name)) return level;
  }
  return null;
}

// The marks of the change view on one level, with the mark of the box of
// the open part.
function changeMarks(change, level, parts, levels) {
  const boxes = new Map();
  const lines = new Map();
  const result = { boxes, lines, open: null };
  if (!change) return result;
  const here = change.level(level.open);
  for (const place of level.boxes) {
    const mark = changeMark(change, here, place.part);
    if (mark) boxes.set(place.part, mark);
  }
  for (const line of here ? here.lines : []) lines.set(lineKey(line.from, line.to), line.change);
  const { open } = level;
  if (open !== null) {
    const above = levelAbove(open, parts, levels);
    if (above) result.open = changeMark(change, change.level(above.open), open);
  }
  return result;
}

// The folders of the picture of an open folder that stand for files with their
// own lines, each one with these files (33i): no way goes through them.
function framesOf({ open, boxes, lines }, parts) {
  if (parts.get(open)?.role === 'app') return new Map();
  const ends = [...new Set(lines.flatMap((line) => [line.from, line.to]))];
  return new Map(boxes.filter((place) => place.look === 'frame' || (place.band !== 'code' && place.name?.endsWith('/')))
    .map(({ part }) => [part, ends.filter((name) => name !== part && isIn(parts, name, part))]).filter(([, names]) => names.length > 0));
}

// The depth of each part that the lines reach from the seeds, forward
// (uses) or back (used by); without the seeds (07d). It does not go on from
// a folder of `frames` (33i).
function walkFrom(seeds, lines, forward, frames) {
  const depth = new Map(seeds.map((name) => [name, 0]));
  let front = seeds;
  while (front.length > 0) {
    const next = [];
    const reached = new Set(front);
    for (const line of lines) {
      const [a, b] = forward ? [line.from, line.to] : [line.to, line.from];
      if (reached.has(a) && !depth.has(b) && !(depth.get(a) && frames.has(a))) {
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
// { uses, direct } (12c). None inside the part.
function impactMarks(level, selected, parts) {
  const now = level.boxes;
  const frames = framesOf(level, parts);
  let seeds;
  if (selected !== null && selected === level.open) {
    seeds = [selected, ...insideBoxes(level).filter((place) => !level.request || place.band === 'code').map((place) => place.part)];
  } else if (hasPlace(now, selected)) {
    seeds = [selected, ...(frames.get(selected) || [])];
  } else {
    return null;
  }
  const { lines } = level;
  const uses = walkFrom(seeds, lines, true, frames);
  const usedBy = walkFrom(seeds, lines, false, frames);
  const boxes = new Map();
  for (const [name, d] of uses) boxes.set(name, { uses: true, direct: d === 1 });
  for (const [name, d] of usedBy) {
    const other = boxes.get(name);
    // In both walks: the direct one, else "used by" (07d).
    if (other?.direct && d > 1) continue;
    boxes.set(name, { uses: false, direct: d === 1 });
  }
  // The boxes in the open folder `src/` have the marks, not the folder (33c).
  const folder = level.flow && now.find((place) => place.look === 'frame' && place.text);
  for (const all of folder ? [boxes, uses, usedBy] : []) all.delete(folder.part);
  // A file has the mark of its folder, when the picture has a box for it.
  const isBox = (name) => hasPlace(now, name);
  const stands = new Set([...frames].filter(([, names]) => names.some((name) => boxes.has(name))).map(([name]) => name));
  for (const name of stands) if (frames.get(name).some((own) => boxes.has(own) && isBox(own))) for (const all of [boxes, uses, usedBy]) all.delete(name);
  const inside = (name) => isIn(parts, name, selected);
  for (const name of boxes.keys()) if (inside(name)) boxes.delete(name);
  const own = new Set(seeds);
  const marks = new Map();
  for (const line of lines) {
    const both = (names) => names.has(line.from) && names.has(line.to);
    const from = own.has(line.from);
    const direct = from || own.has(line.to);
    if (!both(own) && (direct || both(usedBy) || both(uses))) marks.set(lineKey(line.from, line.to), { uses: direct ? from : !both(usedBy), direct });
  }
  return { seeds: own, inside: (name) => inside(name) || stands.has(name), boxes, lines: marks, usedBy, uses, walked: lines };
}

// The shortest ways from a marked box to the selected part: the names of
// the boxes and the keys of the lines on them (12c).
function wayTo(impact, name) {
  const mark = impact.boxes.get(name);
  const boxes = new Set([name]);
  const lines = new Set();
  const depth = mark && (mark.uses ? impact.uses : impact.usedBy);
  const at = (part) => (impact.seeds.has(part) ? 0 : depth.get(part));
  for (const box of mark ? boxes : []) {
    for (const line of impact.walked) {
      const [near, far] = mark.uses ? [line.from, line.to] : [line.to, line.from];
      if (far !== box || at(near) !== at(far) - 1) continue;
      lines.add(lineKey(line.from, line.to));
      boxes.add(near);
    }
  }
  return { boxes, lines };
}

// One of these ways in words, in the direction of the lines "uses":
// `A → B → C` (12c). `label` gives the label of a box.
function wayWords(impact, name, label) {
  const { uses } = impact.boxes.get(name);
  const depth = uses ? impact.uses : impact.usedBy;
  const way = [name];
  for (let at = depth.get(name); at > 0; at -= 1) {
    const last = way[way.length - 1];
    const isNext = (part) => (at === 1 ? impact.seeds.has(part) : depth.get(part) === at - 1);
    const line = impact.walked.find(({ from, to }) => (uses ? to === last && isNext(from) : from === last && isNext(to)));
    way.push(uses ? line.from : line.to);
  }
  return (uses ? way.reverse() : way).map(label).join(' → ');
}

// The word of an impact mark on a box: `▲ used by · direct`.
const impactWord = (mark) => `${mark.uses ? USES : USED_BY} · ${mark.direct ? 'direct' : 'indirect'}`;

// The words of the compared point (13a, "The words"), from `compared` and
// `uncommitted` of the snapshot (14a).
function comparedWords(compared, uncommitted) {
  const short = (compared.commit || '').slice(0, 7);
  const nothing = {
    'first-commit': 'HEAD is the first commit.',
    shallow: 'the parent of HEAD is not in this clone (a shallow clone).',
    'no-commit': 'the repository has no commit yet.',
  }[compared.case];
  if (nothing) return `Nothing to compare: ${nothing}`;
  const words = {
    look: `Compared with ${short}, your last look on ${(compared.time || '').slice(0, 10)}.`,
    parent: `Compared with ${short}, the parent of HEAD. No earlier look at an older commit of this branch.`,
    since: `Compared with ${compared.since}.`,
  }[compared.case];
  if (!words) return `No change to show: the map of ${short} could not be made. ${compared.message || ''}`.trim();
  return uncommitted ? words + ' The map of now includes changes that are not committed.' : words;
}

// The mark of a row of the tree (12c, "The marks in the tree").
function markInTree(name, view, change, removed, impact) {
  const item = view === 'change' && change?.part(name);
  const kind = item?.change ? item.change : (view === 'change' && removed.has(name) && 'removed');
  if (CHANGE_MARKS[kind] && kind !== 'may-be-affected') return { ...CHANGE_MARKS[kind], sign: CHANGE_MARKS[kind].word[0], light: false };
  if (item?.changedInside) return { cls: 'm-changed', word: CHANGED_INSIDE, sign: '~', light: true };
  const mark = view === 'impact' && impact?.boxes.get(name);
  return mark && { cls: mark.uses ? 'i-uses' : 'i-usedby', word: impactWord(mark), sign: mark.uses ? '▼' : '▲', light: !mark.direct };
}

// The marks of a file and a folder with no box in the change view.
const SIGN_MARKS = { '+': 'new', '?': 'new', '~': 'changed', '-': 'removed' };

// The quiet mark of a closed folder row with a marked part inside (12c).
function folderMark(view, marks) {
  if (marks.length === 0) return null;
  if (view === 'change') return { cls: 'm-changed', word: `${CHANGED_INSIDE} this folder`, sign: '~', light: true };
  const usedBy = marks.some((mark) => mark.cls === 'i-usedby');
  const uses = marks.some((mark) => mark.cls === 'i-uses');
  return {
    cls: usedBy ? 'i-usedby' : 'i-uses',
    word: `${[usedBy && USED_BY, uses && USES].filter(Boolean).join(', ')} · inside this folder`,
    sign: `${usedBy ? '▲' : ''}${uses ? '▼' : ''}`,
    light: true,
  };
}

// The change mark of a quiet box: its own sign, or one below it (12c).
function quietMark(node, nodes) {
  const own = SIGN_MARKS[node.sign];
  if (own) return { ...CHANGE_MARKS[own], stale: false };
  const below = (at) => at.children.map((key) => nodes.get(key)).some((child) => child.sign || below(child));
  return below(node) ? { cls: 'm-changed', word: CHANGED_INSIDE, stale: false } : null;
}
