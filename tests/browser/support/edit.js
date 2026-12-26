// A real repository with the hooks of the tool, for the tests of Edit, Save
// and Commit in the card of the served page (29c).

const { expect } = require('@playwright/test');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { NAME, BINARY, ScratchRepo } = require('./repo');
const { serve, stop } = require('./serve');

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.ts': '// Starts the shop.\n\nimport { cart } from "./cart";\nimport { pay } from "./pay";\nconsole.log(cart, pay);\n',
  'lib/cart.ts': '/**\n * @file The cart of a user. It has a limit.\n */\n\nexport const cart = () => 1;\n',
  'lib/pay.ts': 'export const pay = () => 2;\n',
};
const FILE = `docs/${NAME}/descriptions/js-app/lib.toml`;

// A repository with its map and the hooks of the tool; the tool is on the
// `PATH` of the server, so the hooks run this build.
function repository(ignore = '') {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'edit-')));
  const repo = new ScratchRepo(scratch, 'shop');
  for (const [file, text] of Object.entries(FILES)) {
    fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
    fs.writeFileSync(path.join(repo.root, file), text);
  }
  if (ignore) fs.writeFileSync(path.join(repo.root, '.gitignore'), ignore);
  const bin = path.join(scratch, 'bin');
  fs.mkdirSync(bin);
  fs.symlinkSync(BINARY, path.join(bin, NAME));
  repo.env.PATH = `${bin}${path.delimiter}${repo.env.PATH}`;
  repo.git(['config', 'user.name', 'Ada']);
  const ci = repo.env.CI;
  delete repo.env.CI; // In CI, `map` adds no hook.
  repo.run(['map']);
  repo.env.CI = ci;
  repo.commitAll();
  return repo;
}

const card = (page) => page.locator('.card');
const open = (page, server, file) => page.goto(`${server.url}#sel=js-file:lib/${file}`);
const read = (repo) => fs.readFileSync(path.join(repo.root, FILE), 'utf8');

async function served(run, ignore) {
  const repo = repository(ignore);
  const server = await serve(repo, ['open']);
  try {
    await run(repo, server);
  } finally {
    await stop(server);
  }
}

// Does `act`, for example a click on Save, and waits until the page has the
// answer of the server. A press that is lost says so: the page asks at once
// after a press. A slow server does not fail a test, because only the time of
// the test limits the answer.
async function answered(page, address, act) {
  const asked = new Promise((next) => {
    const see = (request) => {
      if (new URL(request.url()).pathname !== address) return;
      page.off('request', see);
      next(request);
    };
    page.on('request', see);
  });
  await act();
  const request = await Promise.race([asked, page.waitForTimeout(5000).then(() => null)]);
  expect(request, `the page sent no request to ${address}: the press was lost`).not.toBeNull();
  const answer = await request.response();
  await answer.finished();
  return answer;
}
const save = (page) => answered(page, '/description', () => card(page).locator('.edit-save').click());
const commit = (page) => answered(page, '/commit', () => card(page).locator('.edit-commit').click());

module.exports = { FILES, FILE, repository, card, open, read, served, answered, save, commit };
