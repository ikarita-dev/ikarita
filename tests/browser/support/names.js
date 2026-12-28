// The names of the files and the folders of a map, and the ones that a card
// shows as dead text (12e, D1113).

// Each path of the list "Parts" of now; a folder ends with `/` (14a).
function pathsOf(data) {
  const all = new Set();
  const read = (items, above) => {
    for (const item of items) {
      if (typeof item === 'number') continue;
      const [, sign, name] = /^(?:\d*([-+~?]?)\/)?(.+)$/s.exec(Array.isArray(item) ? item[0] : item);
      if (sign === '-') continue;
      all.add(above + name);
      if (Array.isArray(item)) read(item.slice(1), above + name);
    }
  };
  // The first numbers are the parts of the root folder.
  read(data.tree.rows, '');
  return [...all];
}

// It runs in the page: the texts of the card that are a name of the map and
// that no click opens. `folders`: a folder counts too.
function deadNames(paths, folders = true) {
  const known = new Set(paths.filter((path) => folders || !path.endsWith('/')));
  const last = new Set([...known].map((path) => /[^/]+\/?$/.exec(path)[0]));
  const live = 'button, a, summary';
  // Not a name that a person can want to open here: the name of the card, the
  // stable name to copy, a sentence of an author, the word of a kind, how a
  // relation was found (its part and its place are links in the same row),
  // the manifest of a description (the map has only its last name).
  const quiet = '.card-head, .stable-name, .doc, .block, .kind, .link-kind, .badge, .tag, .how, .text-from, .item-text, .card-heading, .route-page, .table-column, .why-source, .why-subject';
  const found = new Set();
  const walker = document.createTreeWalker(document.querySelector('.card'), NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const own = walker.currentNode.parentElement;
    if (own.closest(live) || own.closest(quiet)) continue;
    const step = own.closest('.way-step, .entry');
    // The names of a step and of a page have their places under them.
    const isBelow = (word) => step && [...step.querySelectorAll('.place')].some((place) => place.matches(live) && place.textContent.includes(word));
    // A name alone in its element, also with the quiet `/` of a folder.
    for (const node of [own, own.parentElement]) {
      const text = node.textContent.trim();
      if (node.closest('.card-section') && last.has(text) && !node.querySelector(live) && !isBelow(text)) found.add(text);
    }
    // A path in a sentence, with or without its line.
    for (const word of walker.currentNode.textContent.split(/[\s,()]+/)) {
      const path = word.replace(/:\d+$/, '').replace(/\.$/, '');
      if (/[^/]\/.|\.\w/.test(path) && known.has(path) && !isBelow(path)) found.add(path);
    }
  }
  return [...found];
}

module.exports = { pathsOf, deadNames };
