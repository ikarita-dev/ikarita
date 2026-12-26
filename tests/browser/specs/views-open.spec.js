// The views open in each of these cases (D1016, D1017).
//
// A line to a helper under `+N more` has no route in the picture (33c, "The
// lines"): no view measures it, and the view Change shows both ends of a
// new relation.

const { test, expect } = require('../support/test');
const { pages, fileUrl } = require('../support/page');

const NOTE = 'module:library-desk::note13';
const SESSION = 'module:library-desk::session';

const lineOf = (page, from, to) => page.locator(`#map .line[data-from="${from}"][data-to="${to}"]`);

test('Change, Impact and Back open with the motion when some helpers are hidden', async ({ page }) => {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.goto(fileUrl(pages().hidden));
  await page.locator('#map .box').first().waitFor();
  const box = page.locator(`#map .box[data-part="${NOTE}"]`);
  const at = async (view, shows) => {
    await expect(page.locator(`#views [data-view="${view}"]`)).toHaveAttribute('aria-selected', 'true');
    await expect(page).toHaveURL(view === 'structure' ? /#$/ : new RegExp(`view=${view}`));
    await expect(box).toHaveCount(shows ? 1 : 0);
  };
  await at('structure', false);
  await page.locator('#views [data-view="change"]').click();
  await at('change', true);
  const line = lineOf(page, SESSION, NOTE);
  await expect(line).toHaveClass(/m-new/);
  await expect(line.locator('.sign')).toBeVisible();
  await page.locator('#views [data-view="impact"]').click();
  await at('impact', false);
  await page.goBack();
  await at('change', true);
  await page.goBack();
  await at('structure', false);
});

test('Change opens when a database changed and its description did not', async ({ page }) => {
  await page.goto(fileUrl(pages().base));
  await page.locator('#views [data-view="change"]').click();
  await expect(page.locator('#views [data-view="change"]')).toHaveAttribute('aria-selected', 'true');
  const box = page.locator('#map .box[data-part="database:postgresql"]');
  const word = box.locator('.stale-word');
  await expect(word).toHaveText('description not updated');
  const [inner, outer] = [await word.boundingBox(), await box.locator('.shape').boundingBox()];
  expect(inner.y + inner.height).toBeLessThanOrEqual(outer.y + outer.height);
  expect(inner.x + inner.width).toBeLessThanOrEqual(outer.x + outer.width);
});
