// The nodes of a place in the code, the text of a doc comment, and the
// age of a description (12e, 13b).

// What opens a file or a folder: with a server, a plain click on a file of now
// opens it over the map (34a); else a link to GitHub. Null with neither.
function openNode(world, place, content, look, before) {
  const { path, line } = place;
  const isNew = (key) => world.nodes.get(key)?.sign === '?';
  // A file that is in no commit has no address, and a folder with only such
  // files.
  const files = isFolder(path) ? [...world.paths].filter(([own, key]) => own.startsWith(path) && !world.nodes.get(key).folder) : [];
  const isAbsent = files.length > 0 ? files.every(([own, key]) => isNew(key) || world.links.notCommitted.has(own)) : isNew(world.paths.get(path));
  const href = (before || !isAbsent) && codeHref(world.links, place, before);
  const read = !before && !isFolder(path) && world.read && ((event) => world.read(path, line, event));
  if (!href) return read ? actionButton(look, content, read) : null;
  const node = codeLink(content, { href }, look);
  if (read) on(node, 'click', read);
  return node;
}

// `<path>:<line>` or `<path>`, or other words for it. The look `place` is a
// quiet link, below an address that is the link of its row (D1171).
const placeText = ({ path, line }) => (line === null ? path : `${path}:${line}`);
function placeNode(world, place, before, text = breakable(placeText(place)), look = 'place link') {
  return openNode(world, place, text, look, before) || span('place', text);
}

// A path in a text of the card, with its line or with a final `/`: a folder
// with a card opens it. Only text when the list has no such path.
function nameNode(world, path, text) {
  const [, own, end, line = null] = /^(.*?)(\/|:(\d+))?$/.exec(path);
  const key = world.paths.get(own);
  if (!key) return text || path;
  return end === '/' && world.parts.has(key) ? actionButton('place link', text || path, () => world.go(key))
    : placeNode(world, { path: end === '/' ? path : own, line }, false, text);
}

// A doc comment as plain text: paragraphs, blocks of ``` or ~~~, and
// code between backticks. No other markdown.
function docText(text) {
  const blocks = [];
  let lines = [];
  let fence = null;
  const close = () => {
    if (fence) blocks.push(element('pre', 'block', fence.join('\n')));
    else if (lines.length > 0) blocks.push(para('doc', withCode(lines.join(' '))));
    lines = [];
  };
  for (const line of String(text).split('\n')) {
    if (/^\s*(```|~~~)/.test(line)) {
      close();
      fence = fence ? null : [];
    } else if (fence) fence.push(line);
    else if (line.trim() === '') close();
    else lines.push(line.trim());
  }
  close();
  return blocks;
}

// The quiet line of a text of the description file (29a, "Old text"). The
// form `human:` of the file is not for a reader. The commit is a link when
// the places in the code are links.
function writtenLine({ by, at, commit, codeChanged }, links) {
  const words = [by && ` by ${by.replace(/^human:/, '').replace(/^(human)?$/, 'a person')}`, at && ` on ${at.slice(0, 10)}`].filter(Boolean);
  if (commit) {
    const short = commit.slice(0, 7);
    words.push(`${words.length > 0 ? ',' : ''} for commit `, links.now && commit.length === 40
      ? codeLink(short, { href: links.now.replace(/blob\/.*/, `commit/${commit}`), title: commit })
      : span(null, short, { title: commit }));
  }
  return para('age', [words.length > 0 && ['Written', words, '.'], codeChanged && ' The code changed after this text.']);
}

// The age of a description (13b), or null.
function ageWords(age) {
  if (!age) return null;
  if (age.state === 'not-committed') return 'Description changed, not committed.';
  if (age.state === 'not-read') return 'The age of the description was not ready for this page.';
  if (age.state !== 'committed') return 'The age of the description is not known.';
  const commit = `commit ${age.commit.slice(0, 7)}`;
  const count = age.after === 0 ? 'No commit changed' : plural(age.after, 'commit changed', 'commits changed');
  const when = age.oldest ? `on or before ${age.time.slice(0, 10)} (${commit}, the oldest commit in this clone)`
    : `on ${age.time.slice(0, 10)} (${commit})`;
  return `Description last changed ${when}. ${count} this part after that.`;
}
