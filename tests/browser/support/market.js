// `market`: a repository with two programs, five libraries and many services,
// so the services are rows in one frame (33j). The compared point has one more
// program, and a library that calls one service less.

const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const json = (own) => `${JSON.stringify(own, null, 2)}\n`;
const app = (folder, name, packages, more = {}) => ({
  [`${folder}/package.json`]: json({ name, version: '1.0.0', ...more, dependencies: Object.fromEntries(packages.map((own) => [own, own.startsWith('@market/') ? '*' : '1.0.0'])) }),
  [`${folder}/index.js`]: `${packages.map((own, at) => `import own${at} from '${own}';`).join('\n')}\nexport default [${packages.map((own, at) => `own${at}`).join(', ')}];\n`,
});
const program = (name, packages) => app(`apps/${name}`, `@market/${name}`, packages, { type: 'module', scripts: { start: 'node index.js' } });
const library = (name, packages) => app(`packages/${name}`, `@market/${name}`, packages, { type: 'module', main: 'index.js' });
const LIBRARIES = ['mail', 'money', 'search', 'text', 'users'].map((name) => `@market/${name}`);

const NOW = {
  'package.json': json({ name: 'market', private: true, workspaces: ['apps/*', 'packages/*'] }),
  ...program('shop', [...LIBRARIES, 'stripe', 'openai', '@sentry/node', 'pg']),
  ...program('jobs', [...LIBRARIES.slice(0, 2), 'stripe', 'openai', 'twilio']),
  ...library('mail', ['resend', '@sentry/node']),
  ...library('money', ['stripe', 'algoliasearch']),
  ...library('search', []), ...library('text', []), ...library('users', []),
};
const BEFORE = { ...NOW, ...library('money', ['stripe']), ...program('old', ['stripe', 'openai', '@market/text']) };

// The snapshot of `market`.
function marketPage(scratch, out) {
  const market = new ScratchRepo(scratch, 'market');
  write(market.root, BEFORE);
  market.commitAll();
  market.git(['rm', '-r', '-q', '--', '.']);
  write(market.root, NOW);
  market.commitAll();
  const page = out(scratch, 'market.html');
  market.run(['open', '--out', page, '--since', 'HEAD~1']);
  return page;
}

module.exports = { marketPage };
