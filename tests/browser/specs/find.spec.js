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

const QUESTIONS = {
  library: {
    'Where does a request come in?': [word('request'), inPicture('route-file:config/routes.php', 'routes.php', '1 URL')],
    'Which code answers it?': [word('runs'), inPicture('php-folder:src/Controller', 'Controller/', '1 file for 1 URL')],
    'Where is the page of /Books?': [inCard('route-file:config/routes.php', '/Books', 'Books/index.php')],
    'Where are the pages?': [word('shows'), inPicture('template-folder:templates', 'templates/'), inPicture('template-folder:templates/Books', 'Books/')],
    'Where is the data?': [word('asks'), inPicture('php-folder:src/Model', 'Model/', '3 tables')],
    'Which database, and which file chooses it?': [word('reads and writes'), inPicture('database:mysql', 'MySQL', 'chosen in config/app.php')],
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
    'Where is the data?': [inPicture('php-folder:app/Models', 'Models/', '2 models')],
    'Where are the files for the browser?': [inPicture('static-folder:public', 'public/')],
    'Where is `config`?': [inPicture('config-folder:config', 'config/', '2 files')],
    'Where is `database`?': [inPicture('dir:database', 'database/', 'migrations')],
    'Where is `resources`?': [inPicture('js-folder:resources', 'resources/')],
    'Where are the tests?': [inPicture('dir:tests/Feature', 'tests/Feature/', 'test code')],
    'Where is the CI?': [inPicture('dir:.github', '.github/', 'CI')],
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
