// The position (12f; 12g, "Other tests of the page"): a table of texts and
// the position that each gives, the start position, the history of the
// browser, and the zoom that stays when the note changes (finding 3 of the
// audit of M3). Each case opens the page anew, so the page reads the text
// at its start.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, shown, selectBox } = require('../support/page');

const REMOVED = 'crate:shop-legacy-export';
const CRATES = 'dir:crates';
const NOT_ON_MAP = 'The position names a part that is not on this map:';

// [text, view, open, sel, canonical text, notices] on `example-shop`,
// whose `homeOpen` is null. The examples have no removed part with a
// removed parent; that case waits for an example that has one.
const CASES = [
  ['', 'structure', null, null, '', []],
  ['view=change', 'change', null, null, 'view=change', []],
  ['view=structure', 'structure', null, null, '', []],
  ['open=crate:shop-api', 'structure', 'crate:shop-api', null, 'open=crate:shop-api', []],
  ['sel=module:shop-api::auth&open=crate:shop-api&view=impact', 'impact', 'crate:shop-api', 'module:shop-api::auth', 'view=impact&open=crate:shop-api&sel=module:shop-api::auth', []],
  ['open=crate:shop-api&sel=crate:shop-api', 'structure', 'crate:shop-api', 'crate:shop-api', 'open=crate:shop-api&sel=crate:shop-api', []],
  ['open=', 'structure', null, null, '', []],
  ['open=crate%3Ashop-api', 'structure', 'crate:shop-api', null, 'open=crate:shop-api', []],
  ['sel=go-module%3Atools%2Fsync', 'structure', null, 'go-module:tools/sync', 'sel=go-module:tools/sync', []],
  ['sel=crate:shop+api', 'structure', null, null, '', [`${NOT_ON_MAP} crate:shop+api.`]],
  ['sel=%FF', 'structure', null, null, '', [`${NOT_ON_MAP} %FF.`]],
  ['view=bogus', 'structure', null, null, '', ['The position names a view that does not exist: bogus.']],
  ['view=change&open=crate:nope&sel=crate:shop-api', 'structure', null, null, '', [`${NOT_ON_MAP} crate:nope. The page shows home.`]],
  ['open=module:shop-api::auth&sel=crate:shop-core', 'structure', 'crate:shop-api', 'module:shop-api::auth', 'open=crate:shop-api&sel=module:shop-api::auth', []],
  ['sel=module:shop-api::auth', 'structure', 'crate:shop-api', 'module:shop-api::auth', 'open=crate:shop-api&sel=module:shop-api::auth', []],
  ['open=crate:shop-core&sel=module:shop-api::auth', 'structure', 'crate:shop-core', null, 'open=crate:shop-core', ['The position names a part that is not in this picture: module:shop-api::auth.']],
  ['k=key&x=1&junk&view=change&view=impact', 'change', null, null, 'view=change', []],
  // The removed crate was in the folder `crates/` of now (20a).
  [`view=change&open=${REMOVED}`, 'change', CRATES, REMOVED, `view=change&open=${CRATES}&sel=${REMOVED}`, []],
  [`open=${REMOVED}`, 'structure', CRATES, null, `open=${CRATES}`, [`The position names a part that was removed: ${REMOVED}. The page shows the place that contained it.`]],
  [`view=impact&open=${REMOVED}`, 'impact', CRATES, null, `view=impact&open=${CRATES}`, [`The position names a part that was removed: ${REMOVED}. The page shows the place that contained it.`]],
  [`sel=${REMOVED}`, 'structure', CRATES, null, `open=${CRATES}`, [`The position names a part that is not in this picture: ${REMOVED}.`]],
  [`view=change&sel=${REMOVED}`, 'change', CRATES, REMOVED, `view=change&open=${CRATES}&sel=${REMOVED}`, []],
  // The name of a folder, and the old links of a crate that is now in a
  // folder: no notice (20a, "The position and the links"; D256).
  [`open=${CRATES}`, 'structure', CRATES, null, `open=${CRATES}`, []],
  [`sel=${CRATES}`, 'structure', null, CRATES, `sel=${CRATES}`, []],
  ['sel=crate:shop-api', 'structure', CRATES, 'crate:shop-api', `open=${CRATES}&sel=crate:shop-api`, []],
  ['open=&sel=crate:shop-api', 'structure', CRATES, 'crate:shop-api', `open=${CRATES}&sel=crate:shop-api`, []],
  [`open=${CRATES}&sel=crate:shop-api`, 'structure', CRATES, 'crate:shop-api', `open=${CRATES}&sel=crate:shop-api`, []],
  ['open=dir:nope', 'structure', null, null, '', [`${NOT_ON_MAP} dir:nope. The page shows home.`]],
  ['open=&sel=module:shop-api::auth', 'structure', null, null, '', ['The position names a part that is not in this picture: module:shop-api::auth.']],
];

test('each position text gives its position, its canonical text and its notice', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  for (const [text, view, openPart, sel, hash, notices] of CASES) {
    await page.goto('about:blank');
    await open(page, file, text);
    const now = await shown(page);
    expect.soft({ view: now.view, open: now.open, sel: now.sel, hash: now.hash }, text).toEqual({ view, open: openPart, sel, hash });
    const got = await page.locator('#note .notice').allTextContents();
    expect.soft(got, text).toEqual(notices);
  }
  expect(await watched.all()).toEqual([]);
});

test('the start position is read only when the address has no #', async ({ page }) => {
  const file = pages().shopStart;
  const watched = await watch(page, file);
  await open(page, file, null);
  expect(await shown(page)).toMatchObject({ view: 'change', open: 'crate:shop-api', sel: null, hash: 'view=change&open=crate:shop-api' });
  await page.goto('about:blank');
  await open(page, file, '');
  expect(await shown(page)).toMatchObject({ view: 'structure', open: null, hash: '' });
  // The address of home ends with `#`: a reload stays home.
  await page.reload();
  await page.locator('#map .box').first().waitFor();
  expect(await shown(page)).toMatchObject({ view: 'structure', open: null, hash: '' });
  expect(await watched.all()).toEqual([]);
});

test('Back goes to the view before, then to the level before; Forward comes back', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, `open=${CRATES}`);
  await page.click('#map .box[data-part="crate:shop-api"] .inside');
  await selectBox(page, 'module:shop-api::auth');
  await selectBox(page, 'module:shop-api::state');
  await page.click('#views [data-view="impact"]');
  expect((await shown(page)).hash).toBe('view=impact&open=crate:shop-api&sel=module:shop-api::state');
  await page.goBack();
  expect(await shown(page)).toMatchObject({ view: 'structure', open: 'crate:shop-api', sel: 'module:shop-api::state', hash: 'open=crate:shop-api&sel=module:shop-api::state' });
  await page.goBack();
  expect(await shown(page)).toMatchObject({ view: 'structure', open: CRATES, sel: null, hash: `open=${CRATES}` });
  await page.goForward();
  await page.goForward();
  expect(await shown(page)).toMatchObject({ view: 'impact', open: 'crate:shop-api', sel: 'module:shop-api::state' });
  expect(await watched.all()).toEqual([]);
});

// The scale, the top of the stage, and the box nearest to the centre of
// the stage with its place in the window, at the next frame (after the
// page followed the new size of the stage).
function camera(page, part = null) {
  return page.evaluate(async (name) => {
    await new Promise((resolve) => { requestAnimationFrame(() => requestAnimationFrame(resolve)); });
    const stage = document.getElementById('stage').getBoundingClientRect();
    const middle = { x: stage.left + stage.width / 3, y: stage.top + stage.height / 2 };
    // The corner of a box from its matrix: its border changes with a mark
    // or a selection, and some browsers count the border in its rectangle.
    const boxes = [...document.querySelectorAll('#map .box:not(.open-part)')].map((box) => {
      const r = box.querySelector('.shape').getBoundingClientRect();
      return { part: box.dataset.part, x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2, top: box.getScreenCTM().f };
    });
    const near = (b) => Math.hypot(b.x - middle.x, b.y - middle.y);
    const box = name === null ? boxes.sort((a, b) => near(a) - near(b))[0] : boxes.find((b) => b.part === name);
    return { percent: document.getElementById('percent').textContent, stageTop: stage.top, box };
  }, part);
}

// The page of the mode `local` has no line of a snapshot, so its note
// shows and goes away (12b, "The fit"; finding 3 of the audit of M3).
test('the zoom and the place of the picture stay when the note goes away', async ({ page }) => {
  const file = pages().shopLocal;
  const watched = await watch(page, file);
  await open(page, file, 'view=impact');
  await expect(page.locator('#note')).toBeVisible();
  await page.click('#larger');
  await page.click('#larger');
  const before = await camera(page);
  // With a selected part the note of the impact view says what can break
  // (D187); the structure view has no note in the mode `local`.
  await page.click('#views [data-view="structure"]');
  await expect(page.locator('#note')).toBeHidden();
  const after = await camera(page, before.box.part);
  expect(after.stageTop).toBeLessThan(before.stageTop);
  expect(after.percent).toBe(before.percent);
  expect(Math.abs(after.box.top - before.box.top)).toBeLessThan(1);
  expect(await watched.all()).toEqual([]);
});

test('the zoom and the place of the picture stay when the note shows', async ({ page }) => {
  const file = pages().shopLocal;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(page.locator('#note')).toBeHidden();
  await page.click('#smaller');
  const before = await camera(page);
  await page.click('#views [data-view="change"]');
  await expect(page.locator('#note')).toBeVisible();
  const after = await camera(page, before.box.part);
  expect(after.stageTop).toBeGreaterThan(before.stageTop);
  expect(after.percent).toBe(before.percent);
  expect(Math.abs(after.box.top - before.box.top)).toBeLessThan(1);
  expect(await watched.all()).toEqual([]);
});
