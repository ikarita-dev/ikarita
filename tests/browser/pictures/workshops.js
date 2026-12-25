// The two example apps of the site: the same bike workshop in Next.js and
// in Rails, from the examples of the tests. Each repository has two commits,
// and the second one adds the payments with Stripe, so that `What changed?`
// tells one story in the two apps. For make.js and the tests of the site.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('../support/repo');

const APPS = {
  next: {
    example: 'js-next-workshop',
    address: '/example',
    // The part that the tabs of the home page select.
    services: 'js-folder:lib',
    without: ['lib/payments.ts', 'app/api/payments', 'app/invoices/[id]/actions.ts'],
    before: {
      'app/invoices/[id]/page.tsx': [
        ['import { payInvoice } from "./actions";\n', ''],
        ['<form action={payInvoice}><Price cents={invoice.cents} /><button name="id" value={invoice.id}>Pay</button></form>', '<Price cents={invoice.cents} />'],
      ],
      'package.json': [[',\n    "stripe": "^20.0.0"', '']],
    },
  },
  rails: {
    example: 'ruby-rails-workshop',
    address: '/example/rails',
    services: 'ruby-folder:app/services',
    without: ['app/services/take_payment.rb', 'config/initializers/stripe.rb'],
    before: {
      'app/controllers/invoices_controller.rb': [
        [/ {2}def pay\n.*?\n {2}end\n\n {2}def paid\n.*?\n {2}end\n\n/s, ''],
        ['%i[show pay paid]', '%i[show]'],
      ],
      'config/routes.rb': [[/( {2}resources :invoices, only: %i\[index show\]) do\n.*?\n {2}end\n/s, '$1\n']],
      Gemfile: [['gem "stripe", "~> 13.0"\n', '']],
    },
  },
};

// The repository of an app: first with no payment, then with it.
function workshop(scratch, name) {
  const { example, without, before } = APPS[name];
  const repo = ScratchRepo.ofExample(scratch, name, example, 'bike-workshop');
  for (const [file, changes] of Object.entries(before)) {
    const at = path.join(repo.root, file);
    const complete = fs.readFileSync(at, 'utf8');
    fs.writeFileSync(at, changes.reduce((text, [from, to]) => {
      const next = text.replace(from, to);
      if (next === text) throw new Error(`${example}: ${file} has no ${from}`);
      return next;
    }, complete));
  }
  const gone = without.map((file) => `:(literal)${file}`);
  repo.git(['rm', '-r', '-q', '--', ...gone]);
  repo.git(['commit', '-q', '-a', '--no-verify', '-m', 'The workshop']);
  repo.git(['checkout', '-q', 'HEAD~1', '--', '.']);
  repo.git(['commit', '-q', '--no-verify', '-m', 'Take the payments with Stripe']);
  return repo;
}

module.exports = { APPS, workshop };
