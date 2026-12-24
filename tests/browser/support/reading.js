// A repository with files, its page from the local server, and the watch on
// each error and each violation of the content policy, for the tests of the
// text of a file (34a).

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { expect } = require('@playwright/test');
const { ScratchRepo } = require('./repo');
const { serve, stop, watch } = require('./serve');
const { write } = require('./write');

// Runs `run` on the page of a repository with the files; then no error, but
// the ones that `allow` names.
async function reading(page, files, run, { allow } = {}) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'read-')));
  const repo = new ScratchRepo(scratch, 'shop');
  write(repo.root, files);
  repo.commitAll();
  const server = await serve(repo, ['open']);
  const problems = await noProblems(page);
  try {
    await page.goto(server.url);
    await run({ repo, server });
    if (!allow) expect(await problems()).toEqual([]);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const noProblems = watch;

module.exports = { reading, noProblems };
