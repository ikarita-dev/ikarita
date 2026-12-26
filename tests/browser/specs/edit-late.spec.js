// The answer of `/reasons` draws the card again in the view Change (36a). It
// can come while a person presses a button or writes a description: the
// press and the keys must not go away (29c).

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { repository, card, answered, save } = require('../support/edit');
const { serve, stop } = require('../support/serve');

test.use({ offline: false });

// The card of a changed part in the view Change; `/reasons` has its answer
// only after `give`.
async function late(page, run) {
  const repo = repository();
  fs.appendFileSync(path.join(repo.root, 'lib/pay.ts'), 'export const more = 2;\n');
  repo.commitAll();
  const server = await serve(repo, ['open', '--since', 'HEAD~1']);
  let give;
  const wait = new Promise((next) => { give = next; });
  await page.route('**/reasons', async (route) => {
    await wait;
    await route.continue();
  });
  try {
    await page.goto(`${server.url}#view=change&sel=js-file:lib/pay.ts`);
    await expect(card(page)).toContainText('pay.ts');
    await run(async () => {
      const come = page.waitForResponse('**/reasons');
      give();
      await (await come).finished();
      // The page has the time to draw the card again.
      await page.waitForTimeout(300);
    });
    // The page used the answer: its list is behind the card.
    await card(page).getByRole('button', { name: 'Close', exact: true }).click();
    await expect(card(page).locator('.why-row')).not.toHaveCount(0);
  } finally {
    give();
    await stop(server);
  }
}

test('a click on Commit counts when the reasons come between the press and the release', async ({ page }) => {
  await late(page, async (reasons) => {
    await card(page).locator('.edit-open').click();
    await card(page).locator('.edit-field').fill('Pays.');
    await save(page);
    const button = card(page).locator('.edit-commit');
    await answered(page, '/commit', async () => {
      await button.hover();
      await page.mouse.down();
      await reasons();
      await page.mouse.up();
    });
    await expect(card(page).locator('.edit-note')).toHaveText(/^✓ Committed as /);
  });
});

test('the field keeps the focus, the place of the next letter and the keys when the reasons come', async ({ page }) => {
  await late(page, async (reasons) => {
    await card(page).locator('.edit-open').click();
    const field = card(page).locator('.edit-field');
    await field.pressSequentially('Pays order.');
    for (let step = 0; step < 6; step += 1) await field.press('ArrowLeft');
    await reasons();
    await expect(field).toBeFocused();
    await page.keyboard.type('an ');
    await expect(field).toHaveValue('Pays an order.');
  });
});

test('the button with the focus keeps it, and a text that a person reads stays open', async ({ page }) => {
  await late(page, async (reasons) => {
    await card(page).locator('.edit-open').click();
    await card(page).locator('.edit-field').fill('Pays.');
    await save(page);
    await expect(card(page).locator('.edit-commit')).toBeFocused();
    await reasons();
    await expect(card(page).locator('.edit-commit')).toBeFocused();
  });
  await late(page, async (reasons) => {
    await card(page).getByRole('button', { name: 'Read the file' }).click();
    await expect(page.locator('.read-text')).toContainText('export const pay');
    await reasons();
    await expect(page.locator('.read-text')).toContainText('export const pay');
    await page.keyboard.press('Escape');
    await expect(page.locator('.read-text')).toHaveCount(0);
  });
});
