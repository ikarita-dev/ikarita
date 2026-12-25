// The repositories of the test of what leaves the computer (14a, "What a
// snapshot must never hold", 7; D780): an app with new files, in no
// commit, in each of its folders of files. `leaving-<name>` is the page
// of `open --out`, `leaving-<name>-local` the local page.

const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const APPS = {
  cakephp: ['php-cakephp-library', ['config/aa_secretzq.php', 'templates/Books/aa_secretzq.php', 'templates/secretzq/a.php', 'webroot/aa_secretzq.css']],
  workshop: ['php-cakephp-workshop', ['config/aa_secretzq.php', 'templates/Repairs/aa_secretzq.php']],
  laravel: ['content-laravel', ['config/aa_secretzq.php', 'content/aa_secretzq.md', 'resources/views/recipes/aa_secretzq.blade.php', 'public/secretzq.css']],
  rails: ['content-rails', ['content/aa_secretzq.yml', 'public/aa_secretzq.html', 'config/secretzq.yml']],
  next: ['content-next', ['content/lessons/aa_secretzq.mdx', 'public/secretzq/a.svg', 'public/aa_secretzq.svg']],
};

function leavingPages(scratch, out, localPage) {
  const pages = {};
  for (const [name, [example, files]] of Object.entries(APPS)) {
    const repo = ScratchRepo.ofExample(scratch, `leaving-${name}`, example, name);
    const all = [...files, 'aa_secretzq.md', 'secretzq/top.md'];
    write(repo.root, Object.fromEntries(all.map((file) => [file, file.endsWith('.php') ? '<?php\nreturn [];\n' : 'x\n'])));
    const page = `leaving-${name}`;
    pages[page] = out(scratch, `${page}.html`);
    pages[`${page}-local`] = localPage(repo, ['open'], out(scratch, `${page}-local.html`));
    repo.run(['open', '--out', pages[page]]);
  }
  return pages;
}

module.exports = { leavingPages, LEAVING: Object.keys(APPS) };
