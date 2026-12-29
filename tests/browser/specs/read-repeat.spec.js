// A measurement that stays until the cause is known.
// In 2 of 43 rounds of WebKit on Linux, the text of `deep.md` did not come
// after a click, in the test of read-hostile.spec.js. This repeats the steps
// and says what happens, also while a second page keeps the machine busy,
// because the steps before the fault were slow too. It never fails for a slow or a lost click.

const { test } = require('../support/test');
const { reading } = require('../support/reading');
const { trace } = require('../support/read-trace');

test.use({ offline: false });

// The most tries of each part, and its own share of the 60 s: no new try
// starts after it. In `0.1.0-alpha.56` the first two parts used all the time,
// and the last one had no try.
const TIMES = { same: 12, quiet: 6, loaded: 6 };
const SHARE = { same: 15_000, quiet: 20_000, loaded: 20_000 };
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
  // Tries again until the part has its number of tries or its time is over.
  const part = async (kind, times, again) => {
    const from = Date.now();
    while (times.length < TIMES[kind] && Date.now() - from < SHARE[kind]) await again();
  };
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
    if (times.length === 0) {
      console.log(`${name}: NOT MEASURED, no try in its time. This is no good result.`);
      return;
    }
    const good = times.filter((time) => time !== null);
    console.log(`${name}: deep.md ${times.length} times, ${times.length - good.length} not there, the slowest ${good.length ? Math.max(...good) : '-'} ms, all ${times.map((time) => time ?? 'x').join(' ')}`);
  };

  // A second page that draws the large document again and again.
  let isBusy = false;
  const work = async () => {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const own = await context.newPage();
    let drawn = 0;
    await reading(own, FILES, async () => {
      if (await open(own, 'many.md', '.read-document') === null) return;
      // Not with a click: WebKit refuses more than 100 history entries in 10 s.
      while (isBusy) {
        await own.evaluate(() => {
          const old = document.querySelector('.read-document');
          const next = old.cloneNode(true);
          old.replaceWith(next);
          return next.offsetHeight;
        });
        drawn += 1;
      }
    }, { allow: true });
    await context.close();
    return drawn;
  };

  // The same page first: the test that failed opens `deep.md` in the page that
  // showed `many.md`, after `lines.txt`.
  const [same, quiet, loaded] = [[], [], []];
  await reading(page, FILES, async () => {
    const seen = await trace(page);
    await open(page, 'lines.txt', '.read-text');
    await part('same', same, () => step(page, seen, `same page ${same.length + 1}`, same));
  }, { allow: true });
  say('the same page', same);

  const newPage = async (name, times) => {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const own = await context.newPage();
    await reading(own, FILES, async () => {
      const seen = await trace(own);
      await open(own, 'lines.txt', '.read-text');
      await step(own, seen, `${name} ${times.length + 1}`, times);
    }, { allow: true });
    await context.close();
  };
  await part('quiet', quiet, () => newPage('new page', quiet));
  say('a new page each time', quiet);
  isBusy = true;
  const working = work().catch((error) => `an error: ${error.message}`);
  await part('loaded', loaded, () => newPage('new page on a busy machine', loaded));
  isBusy = false;
  say(`a new page beside a busy one, which drew many.md ${await working} times`, loaded);
  console.log(`the measurement needed ${Date.now() - start} ms`);
});
