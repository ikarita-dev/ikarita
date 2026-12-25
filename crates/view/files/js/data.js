// The data inside the page (12a, "The data inside the page"): the
// snapshot in its block, and the page of an error when it cannot be read.

// The versions of the documents that this view knows (14a).
const SNAPSHOT_VERSION = 14;
const MAP_FORMAT = 9;

// The view knows `snapshot` and `now.format` (14a, "The encoding"; 14e,
// step 5).
function knownSnapshot(data) {
  return Boolean(data && data.snapshot === SNAPSHOT_VERSION && data.now && data.now.format === MAP_FORMAT);
}

// The text of the snapshot, which `Share` sends: the block, or its text
// after a Save (29c). The content policy refuses a write into the block.
let savedData = null;
function dataText() {
  return savedData || byId('{{NAME}}-data').textContent;
}

// Puts the new description of a part (29c) in the data and in the snapshot
// that `Share` sends, and in the counts of its pictures.
function keepDescription(data, part, description) {
  const sent = JSON.parse(dataText());
  const first = !part.description && isCode(part) && !hasFacts(part);
  for (const { now, levels } of [data, sent]) {
    now.parts.find((item) => item.name === part.name).description = description;
    for (const { data: level } of levels.flatMap((item) => (item.changed ? [item, item.changed] : [item]))) if (first && level.parts.includes(part.name)) level.facts.noDescription -= 1;
  }
  part.description = description;
  savedData = JSON.stringify(sent);
}

// Null when the block cannot be parsed or has a version that this view
// does not know.
function readData() {
  const block = byId('{{NAME}}-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch (error) {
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
    byId(id).setAttribute('hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  box.setAttribute('role', 'alert');
  byId('stage').appendChild(box);
}

// The map, or the page of an error. Each page but a shared link has a
// data block, also the live map of the site (16a).
function startData() {
  const data = readData();
  if (data === null) showError('The data in this page cannot be read. Run "{{NAME}} open" again.');
  else startMap(data);
}
