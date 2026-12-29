// The way of an address in an app with SQLAlchemy (33l), with the local
// server: the place of a relation, two files with one name, and the words of
// a class on the card of its table.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

test('the card of an address in an app with SQLAlchemy says each table and why it is there', async ({ page }) => {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'orm-')));
  const repo = ScratchRepo.ofExample(scratch, 'tools', 'python-request-orm', 'tools');
  const server = await serve(repo, ['open']);
  const problems = await watch(page);
  const step = (words) => page.locator('.card .way-step', { hasText: words });
  const at = async (address) => {
    await page.goto('about:blank');
    await page.goto(`${server.url}#follow=${encodeURIComponent(address)}`);
    await expect(page.locator('.card h2')).toHaveText(address);
  };
  try {
    // No line of the function names the loans: the relation has the place.
    await at('GET /tools');
    await expect(step('It can read')).toContainText('It can read tools and loans.');
    await expect(step('It can read').locator('.way-place')).toHaveText([/^library\/models\.py:26\s+loans$/, /^library\/routes\.py:19\s+tools$/]);
    // Two files with the name main.py.
    await at('DELETE /notices/{member}');
    await expect(step('sends it to the code').locator('.way-words')).toHaveText('library/main.py and api/main.py join it, notices.py sends it to the code.');
    await at('GET /members/old');
    await step('It can read').getByRole('button', { name: 'old_members' }).click();
    const words = page.locator('.card .table-card .table-words');
    await expect(words).toContainText('The members of the paper cards: the same class name, another table.');
    await expect(words.locator('.why-source')).toHaveText(/^From the text of its class, library\/old\/models\.py:7\s*$/);
    expect(await problems()).toEqual([]);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});
