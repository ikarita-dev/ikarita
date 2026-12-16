// The data inside the page (12a, "The data inside the page"): the
// snapshot in its block, and the page of an error when it cannot be read.

// The versions of the documents that this view knows (14a).
const SNAPSHOT_VERSION = 2;
const MAP_FORMAT = 1;

// True when the view knows the values `snapshot` and `now.format` of a
// snapshot (14a, "The encoding"; 14e, step 5).
function knownSnapshot(data) {
  return Boolean(data && data.snapshot === SNAPSHOT_VERSION && data.now && data.now.format === MAP_FORMAT);
}

// The snapshot of the block, or null when it cannot be parsed or has a
// version that this view does not know.
function readData() {
  const block = document.getElementById('{{NAME}}-data');
  if (!block) return null;
  try {
    const data = JSON.parse(block.textContent);
    return knownSnapshot(data) ? data : null;
  } catch (error) {
    return null;
  }
}

// The page of an error (12a): the three areas stay; the bar keeps the
// name and the switch of the ground; the aside stays, empty; the message
// fills the stage.
function showError(message) {
  document.getElementById('main').classList.remove('no-aside');
  document.getElementById('aside').hidden = false;
  document.getElementById('note').hidden = true;
  // The attribute, not the property: an SVG element has no `hidden`.
  for (const id of ['map', 'title', 'facts', 'size', 'parts', 'path', 'views', 'share']) {
    document.getElementById(id).setAttribute('hidden', '');
  }
  const box = element('div', 'error', [
    element('h1', null, 'The map cannot be opened'),
    element('p', null, message),
  ]);
  box.setAttribute('role', 'alert');
  document.getElementById('stage').appendChild(box);
}
