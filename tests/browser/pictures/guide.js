// Five pictures of the site. Three are for "Read the map", from the example
// `php-cakephp-pages`, for make.js: the section `Addresses to check` of a
// card (33a), and a Markdown file that is open over the map (34a). The text
// of a file comes only from the local server, so the second one needs it.
// The third one is the way of one address (35a) in `php-cakephp-workshop`.
// The fourth one is for "See a change": the list of the changes with their
// reasons (36a) in the bike workshop in Next.js, also from the local server.
// The fifth one is for "Boxes and lines": one map with each shape, from the
// example `rust-request-embedded`.

const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');
const { drawn } = require('./home');
const { workshop } = require('./workshops');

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

// The changes of the workshop after the payments: the day, the message and
// the file of each one. The last one is not committed.
const CHANGES = [
  ['2026-01-07', 'fix(mail): say when a repair is ready', 'Customers called the shop each day to ask if the bike was ready.', 'lib/mail.ts'],
  ['2026-01-08', 'docs: how to start the workshop', 'A new person did not know the first step.', 'README.md'],
  ['2026-01-09', 'fix(bikes): find a bike by its owner', 'Customers know their name, but not the number of their bike.', 'components/bike-search.tsx'],
  [null, null, null, 'app/customers/page.tsx'],
];
const PAYMENTS = ['feat(payments): pay an invoice online', 'Customers had to come back to the shop only to pay.'];

async function whyPicture(browser, scratch, { mapPage, openMap, save }) {
  const folder = path.join(scratch, 'why');
  fs.mkdirSync(folder);
  const repo = workshop(folder, 'next');
  const on = (day) => Object.assign(repo.env, { GIT_AUTHOR_DATE: `${day}T09:00:00Z`, GIT_COMMITTER_DATE: `${day}T09:00:00Z` });
  const commit = (args, words) => repo.git(['commit', '-q', '--no-verify', ...args, ...words.flatMap((text) => ['-m', text])]);
  on('2026-01-06');
  commit(['--amend', '--reset-author'], PAYMENTS);
  for (const [day, subject, reason, file] of CHANGES) {
    fs.appendFileSync(path.join(repo.root, file), file.endsWith('.md') ? 'Run `npm install`, then `npm run dev`.\n' : '// A small change.\n');
    if (!day) continue;
    on(day);
    repo.git(['add', '-A']);
    commit([], [subject, reason]);
  }
  const server = await serve(repo, ['open', '--since', 'HEAD~4']);
  try {
    const page = await mapPage(browser, null, { width: 1440, height: 820 }, false);
    await openMap(page, `${server.url}#view=change`);
    await page.locator('.why-row').nth(CHANGES.length).waitFor();
    await page.waitForTimeout(400);
    await save(browser, 'why.webp', await page.screenshot());
    await page.context().close();
  } finally {
    await stop(server);
  }
}

// A round box, a cylinder, a service, folders, and lines with their words: the
// complete map without the box of the repository above it.
async function shapesPicture(browser, scratch, { mapPage, openMap, scaleTo, save }) {
  const repo = ScratchRepo.ofExample(scratch, 'shapes', 'rust-request-embedded', 'notice-board');
  repo.run(['describe', 'js-app:.', 'Builds the script of the board.', '--by', 'claude-code/claude-opus-5-6']);
  const file = path.join(scratch, 'shapes.html');
  repo.run(['open', '--out', file]);
  const page = await mapPage(browser, null, { width: 1440, height: 900 }, false);
  await openMap(page, pathToFileURL(file).href);
  await scaleTo(page, 88);
  await page.mouse.move(2, 2);
  await page.evaluate(() => { for (const e of document.querySelectorAll('.path-box, .contains')) e.style.visibility = 'hidden'; });
  const at = await page.evaluate(drawn);
  const [x, y] = [Math.floor(at.left - 14), Math.floor(at.top - 14)];
  const clip = { x, y, width: Math.ceil(at.right + 14) - x, height: Math.ceil(at.bottom + 14) - y };
  await save(browser, 'shapes.webp', await page.screenshot({ clip }));
  await page.context().close();
}

async function guidePictures(browser, scratch, { mapPage, openMap, scaleTo, save }) {
  await followPicture(browser, scratch, { mapPage, openMap, save });
  await shapesPicture(browser, scratch, { mapPage, openMap, scaleTo, save });
  await whyPicture(browser, scratch, { mapPage, openMap, save });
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
