// The files of the maps on the page Examples (34a, D1111): a click on a file
// of a real map of the site opens it on GitHub, at the commit of the map.
// Before, it only said how to run the tool.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { ROOT } = require('../support/repo');
const { service, watch } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const data = JSON.parse(fs.readFileSync(path.join(ROOT, 'share-service/site/examples/once-campfire.json'), 'utf8'));
const BASE = `https://github.com/basecamp/once-campfire/blob/${data.commit.id}/`;

for (const width of [1440, 390]) {
  test(`a file of the map of once-campfire opens on GitHub at the commit of the map, ${width} px`, async ({ page, context }) => {
    // GitHub is never asked: each address of it gives a small page.
    await context.route('https://github.com/**', (route) => route.fulfill({ contentType: 'text/html', body: '<p>GitHub</p>' }));
    const problems = await watch(page);
    await page.setViewportSize({ width, height: 850 });
    await page.goto(`${service().origin}/examples/once-campfire#sel=dir:hooks`);
    await expect(page.locator('.card-label')).toHaveText(/hooks/);
    if (width === 390) await page.click('#parts');
    const row = (key) => page.locator(`.tree [data-key="${key}"]`);
    if (await row('/hooks/pre-backup').count() === 0) await row('dir:hooks').locator('.chev').click();
    for (const file of ['README.md', 'hooks/pre-backup']) {
      const [tab] = await Promise.all([context.waitForEvent('page'), row(`/${file}`).click()]);
      await tab.waitForURL(`${BASE}${file}`);
      await tab.close();
      await expect(page.locator('.tree-say')).toBeEmpty();
      await expect(row(`/${file}`).getByRole('img', { name: 'Opens on GitHub in a new tab' })).toBeVisible();
    }
    // The same file in the card of its folder, and the folder (D1113).
    if (width === 390) await page.goto(`${service().origin}/examples/once-campfire?again#sel=dir:hooks`);
    const card = page.locator('.card');
    for (const [name, address] of [['pre-backup', `${BASE}hooks/pre-backup`], ['Open the folder on GitHub', `${BASE.replace('/blob/', '/tree/')}hooks/`]]) {
      const [tab] = await Promise.all([context.waitForEvent('page'), card.getByRole('link', { name }).click()]);
      await tab.waitForURL(address);
      await tab.close();
    }
    expect(problems).toEqual([]);
  });
}
