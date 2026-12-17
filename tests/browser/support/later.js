// The page of a language that the core and the page do not know (D204): the
// Rust test `roles` makes it with a throwaway reader that the tool never
// has. It has one part of each of the five roles.

const { spawnSync } = require('node:child_process');
const { ROOT } = require('./repo');

function laterPage(file) {
  const ran = spawnSync('cargo', ['test', '--locked', '-q', '--test', 'roles', 'the_interactive_page'], {
    cwd: ROOT, env: { ...process.env, IKARITA_ROLES_PAGE: file }, encoding: 'utf8',
  });
  if (ran.status !== 0) throw new Error(`the page of the later language failed: ${ran.stdout}${ran.stderr}`);
  return file;
}

module.exports = { laterPage };
