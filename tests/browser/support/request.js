// The repositories of the tests of the picture of a request (33b, "The
// tests"), beside `library`, the CakePHP app of `folders.js`:
//
// - `orders`: the Laravel app of the examples with the other folders of a
//   real app.
// - `nested`: a repository whose only App is in the folder `site/`.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const ORDERS = {
  '.github/workflows/checks.yml': 'on: push\n',
  '.github/CONTRIBUTING.md': '# How to help\n',
  '.github/SECURITY.md': '# Security\n',
  'lang/fr/orders.php': "<?php\nreturn ['order' => 'commande'];\n",
  'notes/one.xyz': 'x\n',
  'notes/two.xyz': 'x\n',
  'storage/logs/.gitkeep': '',
};

const NESTED = { 'docs/guide.md': '# Guide\n', 'infra/server.yml': 'port: 80\n' };

function requestPages(scratch, out) {
  const orders = ScratchRepo.ofExample(scratch, 'orders', 'php-laravel-shop', 'orders');
  write(orders.root, ORDERS);
  orders.git(['add', '-A', '-f']);
  orders.commitAll();
  const nested = ScratchRepo.ofExample(scratch, 'nested', 'php-cakephp-library', 'nested');
  fs.mkdirSync(path.join(nested.root, 'site'));
  nested.git(['mv', 'bin', 'composer.json', 'config', 'plugins', 'src', 'templates', 'webroot', 'site/']);
  write(nested.root, NESTED);
  nested.commitAll();
  const pages = { orders: out(scratch, 'orders.html'), nested: out(scratch, 'nested.html') };
  orders.run(['open', '--out', pages.orders]);
  nested.run(['open', '--out', pages.nested]);
  return pages;
}

module.exports = { requestPages };
