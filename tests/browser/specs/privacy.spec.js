// The privacy tests 1, 2 and 4 of 14a ("Tests") on the pages of `open
// --out` of the release build: the snapshot and the whole page hold no
// absolute path, no value of the user and the computer of the test, no
// remote address, no author and no name of an untracked file that the map
// does not name; the snapshot has its encoding. Test 3
// (`share` and `open --out` make the same snapshot) is in the tests of
// `share` against the local service (`tests/share/share_link.rs`).

const os = require('node:os');
const fs = require('node:fs');
const { test, expect } = require('@playwright/test');
const { AUTHOR, USER } = require('../support/repo');
const { pages, secrets, snapshot, complete, snapshotText } = require('../support/page');

// Each string value of a JSON value.
function strings(value, out = []) {
  if (typeof value === 'string') out.push(value);
  else if (Array.isArray(value)) value.forEach((item) => strings(item, out));
  else if (value && typeof value === 'object') Object.values(value).forEach((item) => strings(item, out));
  return out;
}

// The strings of the snapshot that are an absolute path. One field can start
// with a `/`: the words of a row in the picture of a folder, `/orders +1`
// (33i). They are a URL only when the part of this row has a route with
// exactly this path in the same snapshot. `raw` has each part of a level as
// it is in the file, `data` has the levels complete.
function absolutePaths(raw, data) {
  const isAbsolute = (text) => /^(\/|[A-Za-z]:[\\/])/.test(text);
  const routes = new Map(data.now.parts.map((part) => [part.name,
    (part.entryPoints || []).map((point) => point.label.replace(/^[A-Z]+ /, ''))]));
  const isUrl = ({ part, text }) => (routes.get(part) || []).includes(text.replace(/ \+\d+$/, ''));
  const withoutUrls = (levels) => levels.map((level, at) => ({
    ...level,
    boxes: level.boxes.map((box, place) => {
      const own = data.levels[at].boxes[place];
      return typeof box.text === 'string' && box.text === own.text && isUrl(own) ? { ...box, text: null } : box;
    }),
  }));
  return [{ ...raw, levels: withoutUrls(raw.levels) }, withoutUrls(data.levels)]
    .flatMap((value) => strings(value)).filter(isAbsolute);
}

// The texts that must never be in a page (14a, "What a snapshot must
// never hold", 2 to 7).
function forbidden() {
  const { scratch, remote, untracked } = secrets();
  const list = [scratch, os.homedir(), os.tmpdir(), '/Users/', '/home/', USER, AUTHOR.name, AUTHOR.email,
    'example.invalid', 'secret', remote, untracked, 'salary-of-a-person'];
  if (os.hostname().length >= 3) list.push(os.hostname());
  return list;
}

for (const key of ['shop', 'fleet', 'shopGithub', 'shopUntracked']) {
  test(`the page ${key} holds nothing of the user, the computer, the remote or the author (14a, 1 and 2)`, () => {
    const file = pages()[key];
    const page = fs.readFileSync(file, 'utf8');
    for (const text of forbidden()) expect(page.includes(text), `the page holds ${text}`).toBe(false);
    // 1. No string of the snapshot is an absolute path.
    // Also a name that the levels hold only as a number (14a, "The levels").
    const levels = strings(complete(file).levels);
    for (const text of forbidden()) expect(levels.some((own) => own.includes(text)), `a level holds ${text}`).toBe(false);
    expect(absolutePaths(snapshot(file), complete(file)), 'an absolute path').toEqual([]);
  });
}

test('only a URL of the part of a row can start with a slash (14a, 1; 33i)', () => {
  const file = pages().shop;
  // The strings that the check finds after a change of the box with the URL,
  // in the file and in the complete levels.
  const found = (change) => {
    const all = [snapshot(file), complete(file)];
    const boxes = complete(file).levels.map((level) => level.boxes);
    const level = boxes.findIndex((own) => own.some((box) => box.text === '/orders +1'));
    const place = boxes[level].findIndex((box) => box.text === '/orders +1');
    for (const data of all) change(data.levels[level].boxes, place, data);
    return absolutePaths(...all);
  };
  expect(found(() => {})).toEqual([]);
  // A path in this field, also with the number of a row.
  for (const text of ['/Users/x/y', '/Users/x/y +1', '/etc/passwd', '/etc/passwd +1', 'C:\\x\\y', '/orders/x', '/orders +1 /etc/passwd']) {
    expect(found((boxes, at) => { boxes[at].text = text; }), text).toEqual([text, text]);
  }
  // The URL of another part, and the URL in another field.
  expect(found((boxes, at) => { boxes[at].text = '/products'; })).toEqual(['/products', '/products']);
  expect(found((boxes, at) => { boxes[at].label = '/orders +1'; })).toEqual(['/orders +1', '/orders +1']);
  // A part that is a path of the computer.
  expect(found((boxes, at, data) => { data.now.parts[0].code.path = '/etc/passwd'; })).toEqual(['/etc/passwd']);
});

test('with a remote of GitHub, only the form of codeLinks names it (14a, 1)', () => {
  const data = snapshot(pages().shopGithub);
  expect(data.codeLinks.now).toMatch(/^https:\/\/github\.com\/example-org\/example-shop\/blob\/[0-9a-f]{40}\/$/);
  expect(data.codeLinks.before).toMatch(/^https:\/\/github\.com\/example-org\/example-shop\/blob\/[0-9a-f]{40}\/$/);
  const rest = JSON.stringify({ ...data, codeLinks: null });
  for (const text of ['github.com', 'example-org', 'git@']) expect(rest.includes(text), text).toBe(false);
});

test('notCommitted holds only the changed file that the map names (14a, 7; 12e, step 5)', () => {
  const data = snapshot(pages().shopUntracked);
  expect(data.uncommitted).toBe(true);
  expect(data.codeLinks.notCommitted).toEqual(['crates/shop-core/src/money.rs']);
});

test('the snapshot inside the page has its encoding and its keys (14a, 4)', () => {
  // Only the shop has routes that the map follows (33c).
  for (const [key, followed] of [['shop', ['reach', 'ways', 'wayLimits', 'notFollowed', 'canReach']], ['fleet', []]]) {
    const text = snapshotText(pages()[key]);
    const data = JSON.parse(text);
    // No space and no line end between the tokens; each `<` as `<`.
    expect(JSON.stringify(data).replace(/</g, '\\u003c')).toBe(text);
    expect(Object.keys(data)).toEqual(['snapshot', 'made', 'mode', 'repository', 'commit', 'uncommitted', 'start',
      'homeOpen', 'folders', 'tree', 'now', ...followed, 'compared', 'change', 'levels', 'ages', 'codeLinks', 'descriptionFiles', 'served']);
    expect(data.mode).toBe('file');
    let direct = 0;
    const { levels } = complete(pages()[key]);
    for (const line of levels.flatMap((level) => [level, level.change, level.full]).filter(Boolean).flatMap((level) => level.lines)) {
      if (line.removed) expect(line.direct).toBeNull();
      else if (line.direct !== null) {
        const relation = data.now.relations[line.direct];
        expect([relation.from, relation.to]).toEqual([line.from, line.to]);
        direct += 1;
      }
    }
    expect(direct).toBeGreaterThan(0);
  }
});
