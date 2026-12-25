// Three pictures of the guide "Read the map" from the example
// `php-cakephp-pages`, for make.js: the section `Addresses to check` of a
// card (33a), and a Markdown file that is open over the map (34a). The text
// of a file comes only from the local server, so the second one needs it.
// The third one is the way of one address (35a) in `php-cakephp-workshop`.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');

const README = `# The library

This app lends the books of a small library.

## What a person can do

- See the list of the books.
- Open a book, and see who has it now.
- Lend a book to a member.

## The words

| Word | What it means |
| --- | --- |
| Loan | One book that one member has at home |
| Member | A person who can borrow a book |

Run \`bin/cake server\`, then open the list of the books.
`;

async function followPicture(browser, scratch, { mapPage, openMap, save }) {
  const server = await serve(ScratchRepo.ofExample(scratch, 'follow', 'php-cakephp-workshop', 'workshop'), ['open']);
  try {
    const page = await mapPage(browser, null, { width: 1440, height: 820 }, false);
    await openMap(page, `${server.url}#follow=${encodeURIComponent('ANY /repairs/{id}/close')}`);
    await page.locator('.card .way-steps').waitFor();
    await save(browser, 'follow.webp', await page.screenshot());
    await page.context().close();
  } finally {
    await stop(server);
  }
}

async function guidePictures(browser, scratch, { mapPage, openMap, save }) {
  await followPicture(browser, scratch, { mapPage, openMap, save });
  const repo = ScratchRepo.ofExample(scratch, 'guide', 'php-cakephp-pages', 'library');
  fs.writeFileSync(path.join(repo.root, 'README.md'), README);
  repo.commitAll();
  const server = await serve(repo, ['open']);
  try {
    const card = await mapPage(browser, null, { width: 1040, height: 760 }, false);
    await openMap(card, `${server.url}#view=impact&sel=template-folder:templates/element`);
    // The head of the card and the section, down to the end of its list.
    const all = await card.locator('section.card').boundingBox();
    const list = await card.locator('section.card .to-check').boundingBox();
    await save(browser, 'addresses.webp', await card.screenshot({ clip: {
      x: all.x, y: all.y, width: all.width, height: Math.round(list.y + list.height + 10 - all.y),
    } }));
    await card.context().close();

    const read = await mapPage(browser, null, { width: 1100, height: 640 }, true);
    await openMap(read, server.url);
    await read.locator('.tree [data-key="/README.md"]').click();
    await read.locator('.read-body').waitFor();
    await read.waitForTimeout(400);
    await save(browser, 'read.webp', await read.screenshot());
    await read.context().close();
  } finally {
    await stop(server);
  }
}

module.exports = { guidePictures };
