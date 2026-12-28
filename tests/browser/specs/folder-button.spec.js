// The button in the head of a card leads to what the card is about (12e,
// D1115): a part that is a folder opens its folder on GitHub, and a part in
// a file opens this file. The five maps of the page Examples have the parts
// of Rails, Laravel, Next.js, Go and Rust.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { reading } = require('../support/reading');
const { serve, stop } = require('../support/serve');
const { write } = require('../support/write');
const { EXAMPLES, mapOf, pageOf } = require('../support/examples');
const { pathsOf } = require('../support/names');

test.use({ offline: false });

const goTo = (page, part) => page.evaluate((text) => new Promise((next) => {
  window.addEventListener('hashchange', () => requestAnimationFrame(() => setTimeout(next)), { once: true });
  window.location.hash = text;
}), `sel=${encodeURIComponent(part)}`);
const link = (page) => page.locator('.card-buttons a');
const code = (page) => page.locator('.card .code .place').first();

// What the card of a part is about, from the names of the map only: a folder
// ends with `/`, and '' is the folder of the repository.
function placeOf(part, paths) {
  const [, kind, name] = /^([^:]*):(.*)$/s.exec(part.name);
  if (part.code.line !== null || part.role === 'outside') return `${part.code.path}#L${part.code.line}`;
  if (kind === 'crate') {
    const homes = [...paths].filter((own) => /(^|\/)Cargo\.toml$/.test(own)).map((own) => own.slice(0, -'Cargo.toml'.length));
    return homes.filter((own) => part.code.path.startsWith(own)).sort((a, b) => a.length - b.length).at(-1);
  }
  if (name === '.') return '';
  if (paths.has(`${name}/`)) return `${name}/`;
  return part.code.path || (paths.has(name) ? name : null);
}

for (const name of EXAMPLES) {
  test(`the button of each card of ${name} leads to what the card is about`, async ({ page }, info) => {
    test.setTimeout(120_000);
    const data = mapOf(name);
    const paths = new Set(pathsOf(data));
    const kinds = new Map();
    for (const part of data.now.parts) {
      const kind = `${part.name.split(':')[0]} ${part.word}`;
      kinds.set(kind, [...(kinds.get(kind) || []), part]);
    }
    await page.goto(pageOf(data, info.outputPath(`${name}.html`)));
    await expect(page.locator('#map .box').first()).toBeAttached();
    const base = data.codeLinks.now;
    let folders = 0;
    // The first, the middle and the last part of each kind.
    for (const all of kinds.values()) {
      for (const part of new Set([all[0], all[Math.floor(all.length / 2)], all.at(-1)])) {
        await goTo(page, part.name);
        // A part on no picture has no card.
        if (await page.locator('.card').isHidden()) continue;
        await expect(page.locator('.card-label')).toHaveText(part.label);
        const place = placeOf(part, paths);
        const isFolder = place === '' || place?.endsWith('/');
        await expect(link(page), part.name).toHaveText(isFolder ? 'Open the folder on GitHub' : 'Read the file on GitHub');
        const href = decodeURIComponent(await link(page).getAttribute('href'));
        // A module of Rust has a name and not a path: its file is in the map.
        if (place === null) expect(paths, part.name).toContain(href.slice(base.length));
        else expect(href, part.name).toBe(`${isFolder ? base.replace('/blob/', '/tree/') : base}${place}`);
        if (isFolder) folders += 1;
        // The line "Code" of a folder is the folder, not one file deep in it.
        if (isFolder && part.role !== 'app' && place !== '') await expect(code(page), part.name).toHaveText(place);
      }
    }
    expect(folders).toBeGreaterThan(1);
  });
}

const FILES = {
  'package.json': '{ "name": "shop", "main": "lib/index.js" }\n',
  'lib/index.js': 'import { cart } from "./deep/cart.js";\nconsole.log(cart);\n',
  'lib/deep/cart.js': 'export const cart = 1;\n',
};

test('with a server, the card of a folder that is a part opens the folder, and never one file in it', async ({ page }) => {
  await reading(page, FILES, async ({ repo, server }) => {
    // The disk has no address: no button, and not the text of a file.
    await page.goto(`${server.url}#sel=js-folder:lib`);
    await page.reload();
    await expect(page.locator('.card-label')).toHaveText('lib');
    await expect(page.locator('.card-buttons')).not.toContainText('Read the file');
    await expect(link(page)).toHaveCount(0);
    repo.git(['remote', 'add', 'origin', 'git@github.com:example-org/shop.git']);
    repo.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
    // A changed file does not take the address of its folder away when the
    // folder has another file; a folder with only new files has none.
    fs.appendFileSync(path.join(repo.root, 'lib/index.js'), '// more\n');
    write(repo.root, { 'lib/new/one.js': 'export const one = 1;\n' });
    const next = await serve(repo, ['open']);
    try {
      await page.goto(`${next.url}#sel=js-folder:lib`);
      await page.reload();
      await expect(link(page)).toHaveText('Open the folder on GitHub');
      await expect(link(page)).toHaveAttribute('href', `https://github.com/example-org/shop/tree/${repo.git(['rev-parse', 'HEAD']).trim()}/lib/`);
      await goTo(page, 'js-folder:lib/new');
      await expect(page.locator('.card-label')).toHaveText('new');
      await expect(link(page)).toHaveCount(0);
      await goTo(page, 'js-file:lib/index.js');
      await expect(page.locator('.card-buttons')).toContainText('Read the file');
    } finally {
      await stop(next);
    }
  }, { allow: /.*/ });
});
