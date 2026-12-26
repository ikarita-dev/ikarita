// The repositories of the tests of the picture of a request (33b, "The
// tests"), beside `library`, the CakePHP app of `folders.js`:
//
// - `orders`: the Laravel app of the examples with the other folders of a
//   real app.
// - `reading`: the CakePHP app of the pages to check, with a folder of a long
//   name and a class that each request can use, and changes of some files.
// - `crowded`: the same app with more folders of templates and more settings
//   than a frame shows, and a change of two that it hides.
// - `workshop` and `theatre`: the CakePHP and the Laravel app whose addresses
//   a person can follow (35a); the ways are compared by hand.
// - `bikes`: the Rails app of a bike workshop (33f).
// - `cycles`: the same workshop in Next.js (33g), with its committed map.
// - `payments`: this workshop when the payments are new, as on the site.
// - `nested`: a repository whose only App is in the folder `site/`.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');
const { workshop } = require('../pictures/workshops');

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

const LONG = 'templates/ReadingRoomMembershipRequests/index.php';
const READING = {
  [LONG]: '<h1>Requests</h1>\n',
  'src/Controller/AppController.php': "<?php\n\nnamespace App\\Controller;\n\nuse App\\Service\\Words;\nuse Cake\\Controller\\Controller;\n\nclass AppController extends Controller\n{\n    public function initialize(): void\n    {\n        $this->set('words', new Words());\n    }\n}\n",
  'src/Service/Words.php': '<?php\n\nnamespace App\\Service;\n\nclass Words\n{\n    public function price(int $cents): string\n    {\n        return (new Money())->text($cents);\n    }\n}\n',
  'src/Service/Money.php': '<?php\n\nnamespace App\\Service;\n\nclass Money\n{\n    public function text(int $cents): string\n    {\n        return (string) $cents;\n    }\n}\n',
};
const CHANGED = ['templates/element/loans.php', 'templates/layout/default.php', 'src/Model/Table/LoansTable.php', LONG];

const CROWDED = Object.fromEntries(Array.from({ length: 20 }, (item, at) => String(at + 10)).flatMap((at) => [
  [`templates/Area${at}/index.php`, '<p>area</p>\n'], [`config/part${at}.ini`, 'a = 1\n']]));
const HIDDEN = ['templates/Area27/index.php', 'config/part27.ini'];

const LOGIN = {
  'packages/sign-in/package.json': '{"name":"@bikes/sign-in","exports":{".":"./src/index.ts"}}\n',
  'packages/sign-in/src/index.ts': 'export { signIn } from "./sign-in";\n',
  'packages/sign-in/src/sign-in.ts': 'import { betterAuth } from "better-auth";\nexport function signIn(send: () => void) { return betterAuth({ send }); }\n',
  'lib/login.ts': 'import { signIn } from "@bikes/sign-in";\nimport { sendCode } from "./letters";\nexport const login = signIn(sendCode);\n',
  'lib/letters.ts': 'import { deliver } from "./post";\nexport const sendCode = () => deliver("code");\nexport const sendBill = () => deliver("bill");\n',
  'lib/post.ts': 'import nodemailer from "nodemailer";\nexport const deliver = (text: string) => nodemailer.createTransport("").sendMail({ text });\n',
  'app/api/login/route.ts': 'import { login } from "@/lib/login";\nexport const GET = () => Response.json(login);\n',
  ...Object.fromEntries([...Array(10).keys()].map((at) => [`lib/notes/n${at}.ts`, `export const note = ${at};\n`])),
  'app/notes/page.tsx': `${[...Array(10).keys()].map((at) => `import "@/lib/notes/n${at}";\n`).join('')}export default function Page() { return null; }\n`,
};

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
  const reading = ScratchRepo.ofExample(scratch, 'reading', 'php-cakephp-pages', 'reading');
  write(reading.root, READING);
  reading.commitAll();
  for (const file of CHANGED) fs.appendFileSync(path.join(reading.root, file), '\n');
  reading.commitAll();
  const crowded = ScratchRepo.ofExample(scratch, 'crowded', 'php-cakephp-pages', 'crowded');
  write(crowded.root, CROWDED);
  crowded.commitAll();
  for (const file of HIDDEN) fs.appendFileSync(path.join(crowded.root, file), '\n');
  crowded.commitAll();
  const pages = { crowded: out(scratch, 'crowded.html'), reading: out(scratch, 'reading.html'), orders: out(scratch, 'orders.html'), nested: out(scratch, 'nested.html') };
  reading.run(['open', '--out', pages.reading, '--since', 'HEAD~1']);
  crowded.run(['open', '--out', pages.crowded, '--since', 'HEAD~1']);
  orders.run(['open', '--out', pages.orders]);
  nested.run(['open', '--out', pages.nested]);
  for (const [name, example] of [['workshop', 'php-cakephp-workshop'], ['theatre', 'php-laravel-theatre'], ['bikes', 'ruby-rails-workshop'], ['cycles', 'js-next-workshop']]) {
    pages[name] = out(scratch, `${name}.html`);
    ScratchRepo.ofExample(scratch, name, example, name).run(['open', '--out', pages[name]]);
  }
  // The payments change after the first commit: a file that the folder of
  // another route comes before, and the page that uses it.
  const paid = ScratchRepo.ofExample(scratch, 'paid', 'js-next-workshop', 'paid');
  for (const file of ['lib/payments.ts', 'app/api/payments/route.ts']) fs.appendFileSync(path.join(paid.root, file), '\n// A change.\n');
  write(paid.root, Object.fromEntries(['parts', 'tools', 'staff', 'days'].flatMap((name) => ['a', 'b', 'c', 'd', 'e'].map((page) => [`app/stock/${name}/${page}/page.tsx`, 'import { Price } from "@/components/price";\nexport default function Page() { return <Price cents={1} />; }\n']))));
  paid.commitAll();
  pages.paid = out(scratch, 'paid.html');
  paid.run(['open', '--out', pages.paid, '--since', 'HEAD~1']);
  pages.payments = out(scratch, 'payments.html');
  fs.mkdirSync(path.join(scratch, 'paid-first'));
  workshop(path.join(scratch, 'paid-first'), 'next').run(['open', '--out', pages.payments, '--since', 'HEAD~1']);
  // The sign-in is a package of the repository, and the way from it to the
  // e-mail is inside `lib/`, with more files than the frame has rows.
  const login = ScratchRepo.ofExample(scratch, 'login', 'js-next-workshop', 'login');
  write(login.root, LOGIN);
  login.commitAll();
  for (const file of ['lib/login.ts', 'lib/notes/n9.ts']) fs.appendFileSync(path.join(login.root, file), '\n// A change.\n');
  login.commitAll();
  pages.login = out(scratch, 'login.html');
  login.run(['open', '--out', pages.login, '--since', 'HEAD~1']);
  return pages;
}

module.exports = { requestPages };
