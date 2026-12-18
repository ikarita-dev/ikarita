// The preview of the template view on a component file (25a, "The
// template view"; D382), in Chromium, Firefox and WebKit: the comment goes
// inside the first script block (`above`), below a long template the list
// starts at the start tag, and a file with no script block gets an HTML
// comment (Vue, Svelte) or the `---` lines (Astro).

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');
const { test, expect } = require('@playwright/test');
const { NAME, BINARY, ScratchRepo } = require('../support/repo');

test.use({ offline: false });

const PACKAGE = '{ "name": "shop", "dependencies": { "vue": "^3.5.0" } }\n';

// A new repository with the files; the one file with no description is the
// proposed part of the view.
function repository(files) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'template-components-')));
  const repo = new ScratchRepo(scratch, 'shop');
  for (const [file, text] of Object.entries({ 'package.json': PACKAGE, ...files })) {
    fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
    fs.writeFileSync(path.join(repo.root, file), text);
  }
  repo.commitAll();
  return repo;
}

// `template` in a terminal: the server and its address.
function serve(repo) {
  const child = spawn(BINARY, ['template'], {
    cwd: repo.root, env: { ...repo.env, [`${NAME.toUpperCase()}_TEST_TERMINAL`]: '1' }, stdio: ['ignore', 'pipe', 'pipe'],
  });
  return new Promise((resolve, reject) => {
    let text = '';
    child.stdout.on('data', (chunk) => {
      text += chunk;
      const found = /(http:\/\/127\.0\.0\.1:\d+\/\S*)\n/.exec(text);
      if (found) resolve({ child, url: found[1] });
    });
    child.on('exit', (code) => reject(new Error(`the server stopped (${code}): ${text}`)));
  });
}

const stop = (server) => new Promise((resolve) => {
  server.child.removeAllListeners('exit');
  server.child.on('exit', resolve);
  server.child.kill('SIGTERM');
});

// The rows of the preview: the number, then the text.
async function rows(page, words) {
  await page.locator('.tpl-row', { hasText: words }).locator('input').check();
  return page.locator('.tpl-top > div').evaluateAll((list) => list.map((row) => [row.firstChild.textContent, row.lastChild.textContent, row.className]));
}

// The main file, which has a description, imports the file of the test.
const MAIN = (file) => `// The start of the shop.\n\nimport "./${file}";\n`;

test('the comment goes inside the first script block, below its start tag', async ({ page }) => {
  const repo = repository({
    'src/main.ts': MAIN('App.vue'),
    'src/App.vue': '<template><RouterView /></template>\n<script setup lang="ts">\nimport TopBar from "./TopBar.vue";\n</script>\n',
    'src/TopBar.vue': '<!-- The bar at the top. -->\n<template><header /></template>\n',
  });
  const server = await serve(repo);
  try {
    await page.goto(server.url);
    await expect(page.locator('.card .card-label')).toHaveText('App.vue');
    const found = await rows(page, 'Plain comment');
    expect(found.slice(0, 5)).toEqual([
      ['1', '<template><RouterView /></template>', ''],
      ['2', '<script setup lang="ts">', ''],
      ['+3', '// What this file does, in one sentence.', 'tpl-add'],
      ['+4', '', 'tpl-add'],
      ['5', 'import TopBar from "./TopBar.vue";', ''],
    ]);
  } finally {
    await stop(server);
  }
});

test('below a long template, the list starts at the start tag of the script', async ({ page }) => {
  const template = `<template>\n${'  <p>A line of the page.</p>\n'.repeat(20)}</template>\n`;
  const repo = repository({
    'src/main.ts': MAIN('Home.vue'),
    'src/Home.vue': `${template}\n<script setup lang="ts">\nconst items = [];\n</script>\n`,
  });
  const server = await serve(repo);
  try {
    await page.goto(server.url);
    const found = await rows(page, 'Plain comment');
    expect(found[0]).toEqual(['', '…', '']);
    expect(found[1]).toEqual(['24', '<script setup lang="ts">', '']);
    expect(found[2]).toEqual(['+25', '// What this file does, in one sentence.', 'tpl-add']);
    expect(found[4]).toEqual(['27', 'const items = [];', '']);
  } finally {
    await stop(server);
  }
});

test('a file with no script block gets an HTML comment, an Astro file the --- lines', async ({ page }) => {
  const vue = repository({
    'src/main.ts': MAIN('Badge.vue'),
    'src/Badge.vue': '<template>\n  <span class="badge"><slot /></span>\n</template>\n',
  });
  let server = await serve(vue);
  try {
    await page.goto(server.url);
    const found = await rows(page, 'Doc comment');
    expect(found[0]).toEqual(['+1', '<!-- What this file does, in one', 'tpl-add']);
    expect(found[1]).toEqual(['+2', '     sentence. -->', 'tpl-add']);
    expect(found[3]).toEqual(['4', '<template>', '']);
  } finally {
    await stop(server);
  }
  const astro = repository({
    'package.json': '{ "name": "site", "dependencies": { "astro": "^5.0.0" } }\n',
    'src/pages/index.astro': '<h1>Home</h1>\n',
  });
  server = await serve(astro);
  try {
    await page.goto(server.url);
    const found = await rows(page, 'Plain comment');
    expect(found.slice(0, 4).map((row) => row[1])).toEqual(['---', '// What this file does, in one sentence.', '---', '']);
    expect(found[4]).toEqual(['5', '<h1>Home</h1>', '']);
  } finally {
    await stop(server);
  }
});
