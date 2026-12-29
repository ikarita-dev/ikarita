// What the first picture leaves for after it (12g): the other levels and the
// folders in them, and the code of the cards, the ways and the marks. An action or an address that comes before that work gets
// the same page as one that comes after it.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { NAME } = require('../support/repo');
const { pages, snapshot, watch, open, fileUrl, encode, shownLevels } = require('../support/page');

// Keeps the work that waits for the first picture: it comes only when the
// page asks for it itself, or with `window.__rest()`.
function hold() {
  const wait = window.setTimeout;
  window.setTimeout = (act, ms, ...more) => {
    if (ms !== undefined || window.__rest) return wait(act, ms, ...more);
    window.__rest = act;
    return 0;
  };
}

// The complete page but its data and the look under the pointer, which the
// browser gives at its own time.
const whole = (page) => page.evaluate(() => {
  const copy = document.body.cloneNode(true);
  for (const node of copy.querySelectorAll('script')) node.remove();
  for (const node of copy.querySelectorAll('.lit, .hint, .one-part')) node.classList.remove('lit', 'hint', 'one-part');
  return copy.innerHTML;
});

const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const row = (page, key) => page.locator(`.row[data-key="${key}"]`);
const enter = async (page, part, key = 'Enter') => {
  await box(page, part).focus();
  await page.keyboard.press(key);
};
const hash = (text) => async (page) => {
  await page.evaluate((next) => new Promise((resolve) => {
    window.addEventListener('hashchange', resolve, { once: true });
    window.location.hash = next;
  }), text);
};

// The first action of a person, on a page of a test.
const FIRST = {
  'a click on a box': ['fleet', (page) => box(page, 'crate:fleet-api').click()],
  'a double click that opens a box': ['fleet', (page) => box(page, 'crate:fleet-api').dblclick()],
  'a double click that opens a folder': ['bikes', (page) => box(page, 'ruby-folder:app/models').dblclick({ position: { x: 20, y: 12 } })],
  'the button "inside"': ['fleet', (page) => box(page, 'crate:fleet-api').locator('.inside').click()],
  'the row "+N more"': ['fleet', (page) => page.locator('#map .more-row').first().press('Enter')],
  'the pointer over a box': ['fleet', (page) => box(page, 'crate:fleet-api').hover()],
  'Enter on a box': ['fleet', (page) => enter(page, 'crate:fleet-api')],
  'Escape after a box': ['fleet', async (page) => { await enter(page, 'crate:fleet-api'); await page.keyboard.press('Escape'); }],
  'the view Change': ['fleet', (page) => page.click('#views [data-view="change"]')],
  'the view Impact': ['fleet', (page) => page.click('#views [data-view="impact"]')],
  'a click on a row of the list': ['fleet', (page) => row(page, 'crate:fleet-cli').locator('.name').click()],
  'a key on a row of the list': ['fleet', async (page) => { await row(page, 'crate:fleet-cli').focus(); await page.keyboard.press('ArrowDown'); await page.keyboard.press('Enter'); }],
  'a row that is a folder with no part': ['bikes', (page) => row(page, 'dir:docs').locator('.name').click()],
  'the legend': ['fleet', (page) => page.click('#facts .legend-button')],
  'an open level in the address': ['fleet', hash('open=crate:fleet-api')],
  'a selected part of Impact in the address': ['fleet', hash('view=impact&sel=crate:fleet-auth')],
  'a folder in the address': ['bikes', hash('view=change&open=ruby-folder:app/models')],
};

async function load(context, name, held, text = '') {
  const page = await context.newPage();
  const watched = await watch(page, pages()[name]);
  if (held) await page.addInitScript(hold);
  await open(page, pages()[name], text);
  await page.waitForFunction((own) => !own || window.__rest, held);
  // The work of the other page is done: a task of the page after its frame.
  if (!held) await page.evaluate(() => new Promise((resolve) => { requestAnimationFrame(() => setTimeout(() => setTimeout(resolve))); }));
  return { page, watched };
}

for (const [name, [file, act]] of Object.entries(FIRST)) {
  test(`before the other levels are read: ${name}`, async ({ context }) => {
    const [early, late] = [await load(context, file, true), await load(context, file, false)];
    const first = await whole(late.page);
    // The first picture is complete without the rest of the work.
    expect(await whole(early.page)).toBe(first);
    for (const { page } of [early, late]) {
      await act(page);
      if (name.includes('pointer')) await expect(page.locator('.row.lit')).toHaveCount(1);
    }
    const after = await whole(late.page);
    expect(after).not.toBe(first);
    expect(await whole(early.page)).toBe(after);
    // The work comes one time: its own turn changes nothing.
    await early.page.evaluate(() => window.__rest());
    expect(await whole(early.page)).toBe(after);
    for (const { watched } of [early, late]) expect(await watched.all()).toEqual([]);
  });
}

for (const name of ['fleet', 'bikes']) {
  test(`a page that starts at an address reads that level first: ${name}`, async ({ context }) => {
    test.setTimeout(120000);
    const data = snapshot(pages()[name]);
    const levels = shownLevels(data).filter((level) => level.open !== data.homeOpen);
    const some = levels.filter((level, at) => at % Math.ceil(levels.length / 6) === 0 || /^(dir|ruby-folder):/.test(level.open));
    for (const { open: part } of some.slice(0, 9)) {
      for (const view of ['', 'view=change&', 'view=impact&']) {
        const text = `${view}open=${part === null ? '' : encode(part)}`;
        const early = await load(context, name, true, text);
        const late = await load(context, name, false, text);
        expect(await early.page.locator('#map .box').count(), text).toBeGreaterThan(0);
        expect(await whole(early.page), text).toBe(await whole(late.page));
        expect(await early.watched.all()).toEqual([]);
        await early.page.close();
        await late.page.close();
      }
    }
  });
}

// Every page of the tests: a function of the later code that the first
// picture asks for is an error here.
test('each first picture shows before the later code starts', async ({ context }) => {
  test.setTimeout(180000);
  let seen = 0;
  for (const [name, file] of Object.entries(pages())) {
    const text = typeof file === 'string' && fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
    if (!text.includes('id="later"')) continue;
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.addInitScript(hold);
    await page.goto(`${fileUrl(file)}#`);
    await page.waitForFunction(() => window.__rest);
    await expect(page.locator('#later'), name).toHaveCount(1);
    expect(await page.locator('#map .box').count(), name).toBeGreaterThan(0);
    await page.evaluate(() => window.__rest());
    await expect(page.locator('#later'), name).toHaveCount(0);
    expect(errors, name).toEqual([]);
    await page.close();
    seen += 1;
  }
  expect(seen).toBeGreaterThan(30);
});

test('a level after the first one that cannot be read stops the page, before and at an action', async ({ context }, info) => {
  const text = fs.readFileSync(pages().fleet, 'utf8');
  const at = text.indexOf('{"open":"crate:fleet-api"', text.indexOf('"levels":[{"open":null,"width"'));
  expect(at).toBeGreaterThan(0);
  const broken = path.join(info.outputDir, 'broken.html');
  fs.mkdirSync(info.outputDir, { recursive: true });
  fs.writeFileSync(broken, text.slice(0, at) + text.slice(at).replace('"boxes":[', '"boxes":[99999,'));
  for (const held of [false, true]) {
    const page = await context.newPage();
    if (held) await page.addInitScript(hold);
    await page.goto(`${fileUrl(broken)}#`);
    if (held) {
      await page.waitForFunction(() => window.__rest);
      await expect(page.locator('.error')).toHaveCount(0);
      await page.click('#facts .legend-button');
    }
    await expect(page.locator('.error p')).toHaveText(`The data in this page cannot be read. Run "${NAME} open" again.`);
    await expect(page.locator('#map')).toBeHidden();
  }
});

test('a box has the words of a mark only while a view marks it', async ({ page }) => {
  await open(page, pages().fleet, '');
  const words = page.locator('#map .mark-word, #map .stale-word');
  await expect(words).toHaveCount(0);
  await page.click('#views [data-view="change"]');
  const marked = page.locator('#map .box.marked');
  expect(await marked.count()).toBeGreaterThan(0);
  await expect(page.locator('#map .box:not(.marked) .mark-word')).toHaveCount(0);
  for (const own of await marked.all()) {
    await expect(own.locator('.mark-word')).toHaveCount(1);
    expect(await own.getAttribute('aria-label')).toMatch(/, (\+ new|~ changed|− removed|! may be affected)/);
  }
  await page.click('#views [data-view="structure"]');
  await expect(words).toHaveCount(0);
});
