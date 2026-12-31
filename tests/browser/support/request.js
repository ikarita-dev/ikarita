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
// - `harbour`: a Laravel app whose routes and pages show Livewire components.
// - `seeds`: a CakePHP app with one more route file in a plugin.
// - `packets`: the same app, whose plugin has a table too: its folder is a
//   large box.
// - `bikes`: the Rails app of a bike workshop (33f).
// - `base`: the same app, whose database changes and not its description.
// - `cycles`: the same workshop in Next.js (33g), with its committed map.
// - `notes`: this workshop with a folder whose actions ask the database
//   themselves, through the file that opens it, and two folders with more
//   files than rows, 81 and 300 (33i).
// - `payments`: this workshop when the payments are new, as on the site.
// - `memos`: a FastAPI app that two programs start, and a second app (33k),
//   with one more address that reads seven tables.
// - `nested`: a repository whose only App is in the folder `site/`.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');
const { workshop } = require('../pictures/workshops');

// A folder of `lib/` with this number of files, which one page uses.
const filled = (folder, count) => {
  const names = [...Array(count).keys()].map((at) => `part-${at + 100}`);
  return {
    ...Object.fromEntries(names.map((name, at) => [`lib/${folder}/${name}.ts`, `${at % 9 ? '' : 'import { db } from "../../db/client";\n'}export const many = ${at};\n`])),
    [`app/${folder}/page.tsx`]: `${names.map((name) => `import "@/lib/${folder}/${name}";\n`).join('')}export default function Page() { return null; }\n`,
  };
};

const NOTES = {
  ...filled('many', 81), ...filled('most', 300),
  'app/notes/page.tsx': 'import { closeRepair } from "./actions";\nexport default function Notes() { return <form action={closeRepair}><button>Close</button></form>; }\n',
  'app/notes/actions.ts': '"use server";\nimport { eq } from "drizzle-orm";\nimport { db } from "../../db/client";\nimport { repairs } from "../../db/schema";\n\nexport async function closeRepair() {\n  await db.update(repairs).set({ status: "done" }).where(eq(repairs.id, 1));\n}\n',
};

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

const PACKETS = { 'plugins/Seeds/src/Model/Table/PacketsTable.php': '<?php\n\nnamespace Seeds\\Model\\Table;\n\nuse Cake\\ORM\\Table;\n\nclass PacketsTable extends Table\n{\n}\n' };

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

// Two ways to sign in on one page: only a call that starts a sign-in reaches
// the options of the library, and each table has the action that uses it.
const JOIN = {
  'lib/auth.ts': `import { betterAuth } from "better-auth";
import { drizzleAdapter } from "better-auth/adapters/drizzle";
import { magicLink } from "better-auth/plugins";
import { db } from "@/db/client";
import { mechanics, sessions } from "@/db/schema";
import { sendLetter } from "./letter";
export const auth = betterAuth({
  database: drizzleAdapter(db, { schema: { user: mechanics, session: sessions } }),
  plugins: [magicLink({ sendMagicLink: async ({ email, url }) => { await sendLetter(email, url); } })],
});
`,
  'lib/letter.ts': 'import nodemailer from "nodemailer";\nexport const sendLetter = (to: string, text: string) => nodemailer.createTransport("").sendMail({ to, text });\n',
  'app/join/actions.ts': `"use server";
import { db } from "@/db/client";
import { bikes, customers } from "@/db/schema";
import { auth } from "@/lib/auth";
export async function askLink(form: FormData) { await db.select().from(customers); await auth.api.signInMagicLink({ body: form }); }
export async function join() { await db.insert(customers).values({}); await db.insert(bikes).values({}); }
`,
  'app/join/page.tsx': 'import { askLink, join } from "./actions";\nexport default function Join() { return <><form action={askLink} /><form action={join} /></>; }\n',
  'app/me/page.tsx': 'import { auth } from "@/lib/auth";\nexport default async function Me() { return <p>{(await auth.api.getSession({}))?.user.name}</p>; }\n',
  'app/api/far/route.ts': 'import { addresses } from "@/lib/far";\nexport async function GET() { return fetch(addresses.stock); }\n',
  'package.json': '{"name":"cycles","dependencies":{"next":"16.0.0","better-auth":"1.0.0","drizzle-orm":"1.0.0","nodemailer":"6.0.0","postgres":"3.0.0","stripe":"1.0.0","@axiomhq/js":"1.0.0","zod":"3.0.0"}}\n',
  'app/api/log/route.ts': 'import { Axiom } from "@axiomhq/js";\nimport { z } from "zod";\nconst logs = new Axiom({ token: process.env.AXIOM_TOKEN ?? "" });\nexport async function POST(own: Request) { logs.ingest("a", z.object({ url: z.string() }).parse(await own.json())); return new Response(); }\n',
  'lib/far.ts': 'export const addresses = { stock: process.env.STOCK ?? "" };\n',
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
  for (const [name, example] of [['workshop', 'php-cakephp-workshop'], ['theatre', 'php-laravel-theatre'], ['harbour', 'php-laravel-livewire-2'], ['doctors', 'python-request-inside'], ['bikes', 'ruby-rails-workshop'], ['cycles', 'js-next-workshop'], ['seeds', 'php-cakephp-routes']]) {
    pages[name] = out(scratch, `${name}.html`);
    ScratchRepo.ofExample(scratch, name, example, name).run(['open', '--out', pages[name]]);
  }
  const memos = ScratchRepo.ofExample(scratch, 'memos', 'python-request-board', 'memos');
  const server = path.join(memos.root, 'board/src/board/server.py');
  const tables = path.join(memos.root, 'board/src/board/db.py');
  fs.appendFileSync(tables, '\nPOLLS = "CREATE TABLE polls (id INTEGER)"\n');
  const all = 'SELECT 1 FROM audit, marks, members, notes, notes_fts, polls, reactions';
  const seven = `    @app.get("/v1/all")\n    async def all_of_it():\n        return await db.read(lambda c: c.execute("${all}"))\n\n`;
  fs.writeFileSync(server, fs.readFileSync(server, 'utf8').replace('    app.include_router(', `${seven}$&`));
  memos.commitAll();
  pages.memos = out(scratch, 'memos.html');
  memos.run(['open', '--out', pages.memos]);
  const packets = ScratchRepo.ofExample(scratch, 'packets', 'php-cakephp-routes', 'packets');
  write(packets.root, PACKETS);
  packets.commitAll();
  pages.packets = out(scratch, 'packets.html');
  packets.run(['open', '--out', pages.packets]);
  const notes = ScratchRepo.ofExample(scratch, 'notes', 'js-next-workshop', 'notes');
  write(notes.root, NOTES);
  notes.commitAll();
  pages.notes = out(scratch, 'notes.html');
  notes.run(['open', '--out', pages.notes]);
  // The database changes, and its description says the same as before.
  const base = ScratchRepo.ofExample(scratch, 'base', 'ruby-rails-workshop', 'base');
  const settings = path.join(base.root, 'config/database.yml');
  fs.writeFileSync(settings, `# The database of the workshop.\n${fs.readFileSync(settings, 'utf8')}`);
  const gems = path.join(base.root, 'Gemfile');
  fs.writeFileSync(gems, fs.readFileSync(gems, 'utf8').replace('~> 1.5', '~> 1.6'));
  base.commitAll();
  pages.base = out(scratch, 'base.html');
  base.run(['open', '--out', pages.base, '--since', 'HEAD~1']);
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
  const join = ScratchRepo.ofExample(scratch, 'join', 'js-next-workshop', 'join');
  write(join.root, JOIN);
  join.commitAll();
  pages.join = out(scratch, 'join.html');
  join.run(['open', '--out', pages.join]);
  return pages;
}

module.exports = { requestPages, PACKETS };
