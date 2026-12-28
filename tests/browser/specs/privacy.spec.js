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
    for (const text of strings(snapshot(file)).concat(levels)) {
      expect(/^(\/|[A-Za-z]:[\\/])/.test(text), `an absolute path: ${text}`).toBe(false);
    }
  });
}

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
