// A measurement for 0.1.0-alpha.55 only, which goes away in the next version.
// In 2 of 43 rounds of WebKit on Linux, the text of `deep.md` did not come
// after a click, in the test of read-hostile.spec.js. This repeats the steps
// and says what happens. It never fails for a slow or a lost click.

const { test } = require('../support/test');
const { reading } = require('../support/reading');
const { trace } = require('../support/read-trace');

test.use({ offline: false });

const TIMES = 12;
// No new step starts after this time, so all of it ends in about 2 minutes.
const END = 85_000;
const SLOW = 2_000;
const HANG = 15_000;
const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'index.js': 'console.log(1);\n',
  'lines.txt': 'a\n'.repeat(400_000),
  'many.md': 'a *b*\n\n'.repeat(20_000),
  'deep.md': `${'> '.repeat(500)}a\n`,
};

test('how long a deep file needs after a very large one', async ({ page, browser, browserName }) => {
  test.skip(!process.env.CI || browserName !== 'webkit' || process.platform !== 'linux', 'only WebKit on the Linux of CI');
  test.setTimeout(4 * 60_000);
  const start = Date.now();
  const inTime = () => Date.now() - start < END;
  // Clicks the row of a file: the time until its text shows, or null.
  const open = async (own, name, shown, most = HANG) => {
    const from = Date.now();
    try {
      await own.locator(`.tree [data-key="/${name}"]`).click({ timeout: most });
      await own.locator(shown).waitFor({ timeout: most });
    } catch {
      return null;
    }
    return Date.now() - from;
  };
  const words = (time) => (time === null ? 'not there' : `${time} ms`);
  // The step that failed, with all that the trace knows when it is slow.
  const step = async (own, seen, name, times) => {
    const large = await open(own, 'many.md', '.read-document');
    const deep = await open(own, 'deep.md', '.read-say');
    times.push(deep);
    if (large !== null && deep !== null && deep <= SLOW) return;
    console.log(`${name}: many.md ${words(large)}, deep.md ${words(deep)}\n  ${await seen.report()}`);
    if (deep !== null) return;
    console.log(`${name}: after one more click, deep.md ${words(await open(own, 'deep.md', '.read-say', 5_000))}\n  ${await seen.report()}`);
  };
  const say = (name, times) => {
    const good = times.filter((time) => time !== null);
    console.log(`${name}: deep.md ${times.length} times, ${times.length - good.length} not there, the slowest ${good.length ? Math.max(...good) : '-'} ms, all ${times.map((time) => time ?? 'x').join(' ')}`);
  };

  const fresh = [];
  while (fresh.length < TIMES && inTime()) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const own = await context.newPage();
    await reading(own, FILES, async () => {
      const seen = await trace(own);
      await open(own, 'lines.txt', '.read-text');
      await step(own, seen, `new page ${fresh.length + 1}`, fresh);
    }, { allow: true });
    await context.close();
  }
  say('a new page each time', fresh);

  const same = [];
  await reading(page, FILES, async () => {
    const seen = await trace(page);
    while (same.length < TIMES && inTime()) await step(page, seen, `same page ${same.length + 1}`, same);
  }, { allow: true });
  say('the same page', same);
  console.log(`the measurement needed ${Date.now() - start} ms`);
});
