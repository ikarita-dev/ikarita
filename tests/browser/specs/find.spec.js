// A person finds the parts (33b, "The tests"): each question has one right
// answer, in the first picture or in the card after one click. A fact that
// needs more clicks fails.

const { test, expect } = require('@playwright/test');
const { pages, watch, open } = require('../support/page');

const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const card = (page) => page.locator('.card');

// The answer in the first picture: a box that a person sees, with words.
const inPicture = (part, ...words) => async (page) => {
  await expect(box(page, part)).toBeInViewport({ ratio: 1 });
  for (const word of words) await expect(box(page, part)).toContainText(word);
};
// The answer in the card after one click on a box of the first picture.
const inCard = (part, ...words) => async (page) => {
  await box(page, part).click({ position: { x: 30, y: 12 } });
  for (const word of words) await expect(card(page)).toContainText(word);
};
const word = (text) => async (page) => {
  await expect(page.locator('#map .line-word', { hasText: new RegExp(`^${text}$`) }).first()).toBeInViewport();
};

// A file of the settings in the first picture, with what it chooses.
const chooses = (file, note) => async (page) => {
  await expect(page.locator('#map .frame-row', { hasText: file })).toContainText(note);
};
// A line that shows with no click.
const line = (from, to) => async (page) => {
  await expect(page.locator(`#map .line:not(.quiet-line)[data-from="${from}"][data-to="${to}"]`)).toHaveCount(1);
};

const QUESTIONS = {
  library: {
    'Where does a request come in?': [word('request'), inPicture('route-file:config/routes.php', 'routes.php', '1 URL')],
    'Which code answers it?': [word('runs'), inPicture('php-folder:src/Controller', 'Controller/', '1 file for 1 URL')],
    'Where is the page of /Books?': [inCard('route-file:config/routes.php', '/Books', 'Books/index.php')],
    'Where are the pages?': [word('shows'), inPicture('template-folder:templates', 'templates/'), inPicture('template-folder:templates/Books', 'Books/')],
    'Where is the data?': [word('asks'), inPicture('php-folder:src/Model', 'Model/', '3 tables')],
    'Which database, and which file chooses it?': [word('reads and writes'), inPicture('database:mysql', 'MySQL', '4 tables'), chooses('app.php', 'chooses MySQL')],
    'Which line chooses the database?': [inCard('database:mysql', 'config/app.php:8')],
    'What does config/app.php choose?': [inCard('config-folder:config', 'app.php', 'chooses MySQL')],
    'Where are the files for the browser?': [inPicture('static-folder:webroot', 'webroot/', '1 .css')],
    'Where is `config`?': [inPicture('config-folder:config', 'config/')],
    'Where is `bin`?': [inPicture('dir:bin', 'bin/', 'command line')],
    'Where is `resources`?': [inPicture('dir:resources/locales/fr', 'resources/locales/fr/', 'translations')],
    'Where are the tests?': [inPicture('dir:tests', 'tests/', 'test code')],
    'Where is the CI?': [inPicture('dir:.github/workflows', '.github/workflows/', 'CI')],
    'What is in the plugin?': [inPicture('php-folder:plugins', 'plugins/Fines/', 'parts inside')],
  },
  orders: {
    'Where does a request come in?': [word('request'), inPicture('route-file:routes', 'routes/', '2 URLs')],
    'Which code answers it?': [word('runs'), inPicture('php-folder:app/Http/Controllers', 'Controllers/')],
    'Where is the page of /orders/7?': [inCard('route-file:routes', '/orders/{order}', 'orders/show.blade.php')],
    'Where are the pages?': [inPicture('template-folder:resources/views', 'views/'), inPicture('template-folder:resources/views/orders', 'orders/')],
    'Where is the data?': [inPicture('php-folder:app/Models', 'Models/', '2 tables')],
    'Where are the files for the browser?': [inPicture('static-folder:public', 'public/')],
    'Where is `config`?': [inPicture('config-folder:config', 'config/', '2 files')],
    'Where is `database`?': [inPicture('dir:database', 'database/', 'migrations')],
    'Where is `resources`?': [inPicture('js-folder:resources', 'resources/')],
    'Where are the tests?': [inPicture('dir:tests/Feature', 'tests/Feature/', 'test code')],
    'Where is the CI?': [inPicture('dir:.github', '.github/', 'CI')],
  },
  bikes: {
    'Where does a request come in?': [word('request'), inPicture('route-file:config/routes.rb', 'routes.rb', '27 URLs')],
    'Which code answers it?': [word('runs'), inPicture('ruby-folder:app/controllers', 'controllers/', '6 files for 27 URLs')],
    'Which code answers /repairs/7/finish?': [inCard('route-file:config/routes.rb', '/repairs/:id/finish', 'repairs_controller.rb')],
    'Where is the page of /invoices/7?': [inCard('route-file:config/routes.rb', '/invoices/:id', 'invoices/show.html.erb')],
    'Where are the pages?': [word('shows'), inPicture('template-folder:app/views', 'views/'), inPicture('template-folder:app/views/bikes', 'bikes/', '5 files')],
    'Where is the data?': [word('asks'), inPicture('ruby-folder:app/models', 'models/', '7 tables: repairs, bikes, customers +4')],
    'Which database, and which file chooses it?': [word('reads and writes'), inPicture('database:postgresql', 'PostgreSQL', '7 tables'), inPicture('config-folder:config', 'config/'), chooses('database.yml', 'chooses PostgreSQL')],
    'Which line chooses the database?': [inCard('database:postgresql', 'config/database.yml:')],
    'Where are the files for the browser?': [word('loads scripts'), inPicture('js-folder:app/javascript', 'javascript/', '5 files')],
    'Which code takes a payment, and with which service?': [word('takes payments'), inPicture('ruby-folder:app/services', 'services/'), inPicture('service:stripe', 'Stripe', 'payment service'), line('ruby-folder:app/services', 'service:stripe')],
    'Which code sends the e-mails, and where?': [word('sends e-mails'), inPicture('ruby-folder:app/mailers', 'mailers/'), inPicture('service:smtp', 'SMTP', 'host in the settings'), line('ruby-folder:app/mailers', 'service:smtp')],
    'What runs with no request?': [inPicture('recurring-task:collection_reminder', 'collection_reminder'), line('recurring-task:collection_reminder', 'ruby-folder:app/jobs')],
    'Where are the helpers?': [inPicture('ruby-folder:app/helpers', 'helpers/')],
    'Where is `db`?': [inPicture('dir:db', 'db/', 'migrations')],
    'Where are the tests?': [inPicture('dir:test', 'test/', 'test code')],
  },
  cycles: {
    'Where does a request come in?': [word('request'), inPicture('js-file:proxy.ts', 'proxy.ts', 'proxy', 'runs before the routes')],
    'Which code answers it?': [word('runs'), inPicture('js-folder:app', 'app/'), line('js-file:proxy.ts', 'js-folder:app')],
    'Where is the page of /repairs/7?': [inPicture('js-folder:app/repairs/[id]', '[id]/', '/repairs/[id]')],
    'Where is the code of the form of /repairs/new?': [inPicture('js-folder:app/repairs/new', 'new/', '/repairs/new · + actions.ts')],
    'Where are the addresses with no page?': [inPicture('js-folder:app/api', 'api/', '2 URLs')],
    'Where are the pieces of the pages, and which run in the browser?': [word('shows'), inPicture('js-folder:components', 'components/', '4 files, 2 run in the browser')],
    'What does the browser ask later?': [word('requests'), line('js-folder:components', 'js-folder:app')],
    'Where is the data?': [word('asks'), inPicture('js-folder:db', 'db/', '6 tables: repairs, bikes, invoices +3')],
    'Which database?': [word('reads and writes'), inPicture('database:postgresql', 'PostgreSQL', '6 tables')],
    'Which code takes a payment, and with which service?': [inPicture('js-file:lib/payments.ts', 'payments.ts', 'takes payments'), inPicture('service:stripe', 'Stripe', 'payment service'), line('js-file:lib/payments.ts', 'service:stripe')],
    'Which code sends the e-mails, and where?': [inPicture('js-file:lib/mail.ts', 'mail.ts', 'sends e-mails'), inPicture('service:smtp', 'SMTP', 'host in the settings'), line('js-file:lib/mail.ts', 'service:smtp')],
    'Where are the files that each person can open?': [inPicture('static-folder:public', 'public/', '1 file')],
    'Is the folder of the map a part of the app?': [async (page) => {
      await expect(page.locator('#map .box', { hasText: 'docs/' })).toHaveCount(0);
      await expect(page.locator('#map')).not.toContainText('docs/ikarita');
    }],
  },
};

for (const [name, questions] of Object.entries(QUESTIONS)) {
  for (const [question, answers] of Object.entries(questions)) {
    test(`${name}: ${question}`, async ({ page }) => {
      const file = pages()[name];
      const watched = await watch(page, file);
      await open(page, file);
      for (const answer of answers) await answer(page);
      expect(await watched.all()).toEqual([]);
    });
  }
}
