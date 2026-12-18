// The pages of the TypeScript and JavaScript reader (19a to 19e): a
// folder with 150 code files (ticket 23, slice 6), the files that an App
// leaves out, the languages that the map cannot read, a Worker that
// serves a website, and the text of a package.json.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');

// The number of code files of the large folder: real folders have up to
// 146 files (19d, need 14).
const LARGE = 150;

function write(root, files) {
  for (const [file, text] of Object.entries(files)) {
    fs.mkdirSync(path.join(root, path.dirname(file)), { recursive: true });
    fs.writeFileSync(path.join(root, file), text);
  }
}

// A website whose `src/parts/` holds 150 files, as a real folder of
// components: 10 shared files, and 140 files that each import two of them.
function largeFiles() {
  const files = {
    'package.json': '{ "name": "shop-web", "dependencies": { "react": "^19.0.0" } }\n',
    'index.html': '<!doctype html><script type="module" src="/src/main.ts"></script>\n',
    'src/main.ts': 'import "./parts/part-000";\n',
  };
  const name = (k) => `part-${String(k).padStart(3, '0')}`;
  for (let n = 0; n < LARGE; n += 1) {
    const imports = n < 10 ? '' : `import "./${name(n % 10)}";\nimport "./${name((n * 3) % 10)}";\n`;
    files[`src/parts/${name(n)}.ts`] = `// Shows part ${n} of the shop.\n\n${imports}`;
  }
  return files;
}

// A website whose only content is `src/`, whose only content is `app/`
// (19d, need 13), next to a library, so that home shows both.
const STEPS = {
  'web/package.json': '{ "name": "web" }\n',
  'web/index.html': '<!doctype html><script type="module" src="/src/app/cart.ts"></script>\n',
  'web/vite.config.ts': 'export default {};\n',
  'web/src/app/cart.ts': '// The cart.\n\nimport "./list";\n',
  'web/src/app/list.ts': '// The list of the cart.\n',
  'money/package.json': '{ "name": "money", "main": "index.js" }\n',
  'money/index.js': '// The money.\n\nexports.zero = 0;\n',
};

function jsPages(scratch, out) {
  const steps = new ScratchRepo(scratch, 'js-steps', 'shop');
  write(steps.root, STEPS);
  steps.commitAll();
  const large = new ScratchRepo(scratch, 'js-large');
  write(large.root, largeFiles());
  large.commitAll();
  const pages = {
    jsLarge: out(scratch, 'js-large.html'),
    jsLeftOut: out(scratch, 'js-left-out.html'),
    jsComponents: out(scratch, 'js-components.html'),
    jsNotRead: out(scratch, 'js-not-read.html'),
    jsServed: out(scratch, 'js-served.html'),
    jsOne: out(scratch, 'js-one.html'),
    jsSteps: out(scratch, 'js-steps.html'),
  };
  steps.run(['open', '--out', pages.jsSteps]);
  large.run(['open', '--out', pages.jsLarge]);
  ScratchRepo.ofExample(scratch, 'js-left-out', 'js-left-out').run(['open', '--out', pages.jsLeftOut]);
  ScratchRepo.ofExample(scratch, 'js-components', 'js-component-files').run(['open', '--out', pages.jsComponents]);
  ScratchRepo.ofExample(scratch, 'js-not-read', 'mixed-root-folder').run(['open', '--out', pages.jsNotRead]);
  ScratchRepo.ofExample(scratch, 'js-served', 'mixed-worker-website').run(['open', '--out', pages.jsServed]);
  ScratchRepo.ofExample(scratch, 'js-one', 'js-one-package').run(['open', '--out', pages.jsOne]);
  return pages;
}

module.exports = { LARGE, jsPages };
