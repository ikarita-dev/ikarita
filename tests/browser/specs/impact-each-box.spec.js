// A click on each box (12c, 12g): in each view, on each picture of the map of
// each example, a click selects the box and opens its card, with no error of
// the page. In the impact view, each step of a way in words is a line of the
// map. Before 0.1.0-alpha.62 a click in Impact on many boxes of a map with an
// open folder threw an error, and the card of the part before stayed.
// Chromium takes each example. Firefox and WebKit take the pictures with an
// open folder, in the impact view: the script is the same.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { EXAMPLES, ScratchRepo } = require('../support/repo');
const { complete, canonical, open, goTo, shownLevels } = require('../support/page');

// The number of groups: each one is a test, so that they run side by side.
const GROUPS = 4;
// One example with many ways in words for each group, whatever its place in the
// list is: a new example moves the other ones to another group.
const WITH_WAYS = ['go-request-packages', 'python-request-board', 'rust-request-library', 'rust-request-modules'];
const names = fs.readdirSync(EXAMPLES).filter((name) => fs.existsSync(path.join(EXAMPLES, name, 'repo')) && !name.endsWith('-before'));
const examples = [...WITH_WAYS, ...names.filter((name) => !WITH_WAYS.includes(name))];

let scratch;
test.beforeAll(() => { scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'each-box-'))); });
test.afterAll(() => fs.rmSync(scratch, { recursive: true, force: true }));

function pageOf(example) {
  const repo = ScratchRepo.ofExample(scratch, example, example);
  const file = path.join(scratch, `${example}.html`);
  repo.run(['open', '--out', file]);
  return file;
}

// Clicks each box that shows, in the page. It gives, for each box, if the page
// then selects it, if a new card is open, and the ways in words.
async function clickEach(pause) {
  const find = (name) => [...document.querySelectorAll('#map .box:not(.open-part)')].find((box) => box.dataset.part === name);
  const names = new Set([...document.querySelectorAll('#map .box:not(.open-part)')].map((box) => box.dataset.part));
  const results = [];
  for (const name of names) {
    const box = find(name);
    if (!box || box.classList.contains('selected')) continue;
    for (const old of document.querySelectorAll('.card-content > *')) old.dataset.old = '';
    box.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    const isOpen = () => document.querySelector('.card:not([hidden]) .card-content > :not([data-old])') !== null;
    for (let frame = 0; frame < 5 && !isOpen(); frame += 1) await new Promise(requestAnimationFrame);
    const ways = [...document.querySelectorAll('#map .box.indirect')].map((own) => own.getAttribute('aria-label').match(/ indirect: (.*?)(?:, \d+ .*)?$/)?.[1]);
    if (pause) await new Promise((resolve) => { setTimeout(resolve, pause); });
    results.push({ name, selected: Boolean(find(name)?.classList.contains('selected')), card: isOpen(), ways });
  }
  return results;
}

// The words of each line of a level, `A → B`: the names in the data, before
// the page gives the folder and its box `other files` one part.
function linesInWords(data, level) {
  const names = new Map(data.now.parts.map((part) => [part.name, part.label]));
  for (const { boxes } of [level.full, level].filter(Boolean)) for (const box of boxes) if (box.name) names.set(box.part, box.name);
  return new Set(level.lines.map((line) => `${names.get(line.from)} → ${names.get(line.to)}`));
}

test.describe.configure({ mode: 'parallel' });
for (let group = 0; group < GROUPS; group += 1) {
  test(`a click on each box opens its card, with no error (${group + 1} of ${GROUPS})`, async ({ page, browserName }) => {
    test.setTimeout(300_000);
    const isFirst = browserName === 'chromium';
    let ways = 0;
    for (const example of examples.filter((_, at) => at % GROUPS === group)) {
      const file = pageOf(example);
      const data = complete(file);
      const levels = shownLevels(data).filter((level) => level.boxes.length > 0 && (isFirst || level.flow));
      if (levels.length > 0) await open(page, file, '');
      for (const level of levels) {
        for (const view of isFirst && level.flow ? ['impact', 'structure', 'change'] : ['impact']) {
          await goTo(page, canonical({ view, open: level.open }, data.homeOpen));
          const at = `${example}, ${view}, ${level.open}`;
          const results = await page.evaluate(clickEach, browserName === 'webkit' ? 110 : 0);
          expect(results.filter((item) => !item.selected || !item.card), at).toEqual([]);
          if (!level.flow || view !== 'impact') continue;
          const lines = linesInWords(data, level);
          for (const way of results.flatMap((item) => item.ways)) {
            const steps = way.split(' → ');
            expect(steps.length, `${at}: ${way}`).toBeGreaterThan(2);
            for (let step = 1; step < steps.length; step += 1) expect(lines, `${at}: ${way}`).toContain(`${steps[step - 1]} → ${steps[step]}`);
            ways += 1;
          }
        }
      }
    }
    expect(ways).toBeGreaterThan(5);
  });
}
