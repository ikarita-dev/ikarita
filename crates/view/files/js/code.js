// A place in the code and its link, the text of a doc comment, and the
// age of a description (12e, 13b).

// The one form of a base address that makes a link (12e).
const CODE_BASE = /^https:\/\/github\.com\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\/blob\/[0-9a-f]{40}\/$/;

// Each UTF-8 byte of a text that does not match `keep` as `%XX`.
function percent(text, keep) {
  let out = '';
  for (const byte of new TextEncoder().encode(text)) {
    const c = String.fromCharCode(byte);
    out += keep.test(c) ? c : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }
  return out;
}

// A base of another form is null.
function readLinks(data) {
  const links = data.codeLinks || {};
  const base = (text) => (CODE_BASE.test(text) ? text : null);
  return { now: base(links.now), before: base(links.before), notCommitted: new Set(links.notCommitted || []) };
}

const codeLink = (text, attributes, look = 'place link') => element('a', look, text, { ...attributes, target: '_blank', rel: 'noopener noreferrer' });

const isFolder = (path) => /^$|\/$/.test(path);

// The address of that exact place, or null; `before` has no test of
// `notCommitted` (D146). A folder ends with `/` (28a), and '' is the
// folder of the repository.
function codeHref(links, { path, line }, before) {
  const base = before ? links.before : links.now;
  // A browser resolves `..`: the link would go to another repository.
  if (!base || /(^|\/)\.\.?(\/|$)/.test(path) || (!before && links.notCommitted.has(path))) return null;
  return `${isFolder(path) ? base.replace('/blob/', '/tree/') : base}${path.split('/').map((name) => percent(name, /[A-Za-z0-9\-._~]/)).join('/')}${line === null ? '' : `#L${line}`}`;
}

// The sign of a file that opens on GitHub and not in the map.
const outSign = () => span('out', '↗', { role: 'img', 'aria-label': 'Opens on GitHub in a new tab' });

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

// `<path>:<line>` or `<path>`, or other words for it.
const placeText = ({ path, line }) => (line === null ? path : `${path}:${line}`);
function placeNode(world, place, before, text = breakable(placeText(place))) {
  return openNode(world, place, text, 'place link', before) || span('place', text);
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
