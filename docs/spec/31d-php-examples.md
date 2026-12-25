---
type: Spec
title: "ikarita spec 31d — the PHP reader: examples, tests, data, order of work, size, speed and risks"
description: "The made-up example repositories of release A of the PHP reader (a Laravel app, a Symfony app, a CakePHP app, a plain library, a monorepo, a website with no composer.json, descriptions, class names, files with errors), the tests, the change of the map data and of the committed map, the order of work in slices with a checkpoint for the owner, the size and the speed goal, and the risks. The fourth of seven files on the PHP reader; the owner accepted the plan on 2026-12-23."
tags: [ikarita, spec, php, issue-9]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T03:29:48+09:00" }
---

This file is the fourth of seven files on the PHP reader (release A). All
examples are made up and public, in `testdata/examples/`, in the form of
19e: `repo/` and `expected/`.

# The example repositories

**php-laravel-shop.** A Laravel app in the root folder. `composer.json`:
the name `acme/shop`, the description `Orders and receipts for small
sellers.`, `laravel/framework`, `stripe/stripe-php`, `aws/aws-sdk-php`;
`phpunit/phpunit` in `require-dev`; `App\` → `app/`, and the two maps of
`database/`. `artisan`, `bootstrap/app.php`, `routes/web.php`,
`config/database.php` (`env('DB_CONNECTION', 'mysql')` and five
connections), `config/services.php` (`env('STRIPE_SECRET')`),
`public/index.php`, `public/favicon.ico`,
`resources/views/orders/show.blade.php`, a migration, a factory, a test.
Files:

- `app/Models/Order.php` (a PHPDoc block, then `#[ObservedBy(…)]`;
  `belongsTo(Customer::class)`), `app/Models/Customer.php` (no comment);
- `app/Http/Controllers/Controller.php`, `…/OrderController.php` (names
  `Order`, `RefundOrder`, `OrderPaid::dispatch`);
- `app/Services/Billing/RefundOrder.php` (`Stripe\Refund`; `Receipt` of
  the same namespace, with no `use`), `…/Billing/Receipt.php`;
- `app/Contracts/Gateway.php`, `app/Services/Billing/StripeGateway.php`,
  `app/Providers/AppServiceProvider.php` (`bind(Gateway::class,
  StripeGateway::class)`);
- `app/Events/OrderPaid.php`, `app/Listeners/SendReceipt.php`
  (`handle(OrderPaid $event)`), `app/Jobs/StoreReceipt.php` (`Aws\S3`);
- `app/helpers.php` (`autoload.files`; `format_price`, which
  `Receipt.php` calls);
- `package.json` (`vite build`, `laravel-vite-plugin`),
  `vite.config.js`, `resources/js/app.js`, `resources/js/cart.js`.

Expected: one App `php-app:.`, `Laravel app`, label `shop`, output
`website`; no `js-app`, and `js-folder:resources/js` with the word
`browser code`; the words of the known folders; solid lines
`OrderController.php` → `Order.php`, `RefundOrder.php`, `OrderPaid.php`;
`Order.php` → `Customer.php`; `RefundOrder.php` → `Receipt.php`;
`SendReceipt.php` → `OrderPaid.php`; the provider → `Gateway.php` and
`StripeGateway.php`; a dashed line `Receipt.php` → `helpers.php`; no line
to `Controller.php`, but the fact `base-class`; Stripe, S3 storage, MySQL
(from both models, one box, with the note of the default); no box for the
other four connections; `static-folder:public` with `1 .ico`; the variable
`STRIPE_SECRET`; the quiet line with the test, the scripts and the
configuration.

**php-symfony-desk.** A Symfony app in `api/`: `composer.json` with
`symfony/framework-bundle`, `doctrine/orm`, `ext-pdo_pgsql`,
`symfony/postmark-mailer`; `src/Kernel.php`, `src/Entity/Ticket.php`
(`#[ORM\ManyToOne(targetEntity: Agent::class)]`), `src/Entity/Agent.php`,
`src/Repository/TicketRepository.php`,
`src/Controller/TicketController.php` (a constructor with
`TicketRepository`), `src/Message/CloseTicket.php`,
`src/MessageHandler/CloseTicketHandler.php`,
`src/DataFixtures/AppFixtures.php`, `config/packages/doctrine.yaml`
(`url: '%env(resolve:DATABASE_URL)%'`), `importmap.php`, `assets/app.js`,
`assets/controllers/menu_controller.js`, `templates/`, `migrations/`,
`public/index.php`. Expected: `Symfony app`; PostgreSQL by the extension;
Postmark; `DATABASE_URL`; `assets` with `browser code`; the fixtures as
tests; no `public` part (only `index.php`, which is configuration).

**php-cakephp-library.** A CakePHP app: `src/Application.php`,
`src/Controller/AppController.php`, `BooksController.php`
(`$this->Books`, `fetchTable('Loans')`),
`src/Model/Table/BooksTable.php` (`belongsTo('Authors')`, `hasMany`
with `className`), `LoansTable.php`, `AuthorsTable.php`,
`src/Model/Entity/Book.php`, the block `Books Controller` above a class,
`plugins/Fines/src/…` with no `composer.json` (mapped in the root),
`config/app.php` (`Mysql::class`), `templates/Books/index.php`,
`webroot/css/main.css`, the texts of the skeleton in `composer.json`.
Expected: the label `.` and no description (D555); dashed lines to the
tables; `plugins/Fines` inside the App; no description for
`BooksController.php`; `static-folder:webroot`; no part for `templates`.

**php-library-plain.** A library `acme/invoices` with PSR-4, a `bin`, a
class with no namespace import, and `tests/`. Expected: `command-line
program`; the label `acme/invoices`; solid lines in one namespace.

**php-monorepo.** `composer.json` in the root (maps `packages/*/src`),
`packages/money` and `packages/tax` (each with a manifest; `tax` requires
`acme/money`), `apps/admin` (a Laravel app that requires both by a `path`
repository), `tools/composer.json` with only `phpstan/phpstan`. Expected:
three Apps, no root App, no `tools`; the `package-dependency` lines; a
solid line from a file of `apps/admin` to a file of `packages/tax`.

**php-website-plain.** No `composer.json`: `public/index.php` with HTML
and `require __DIR__ . '/../lib/db.php'`, `lib/db.php` with a class and
`include 'config.php'`, `lib/format.php` with functions. And a Go module
beside it. Expected: `PHP website`; the solid and dashed lines; the static
folder with `index.php` inside it.

**php-laravel-mix.** An older Laravel app with Laravel Mix: a `package.json`
with only `devDependencies`, `webpack.mix.js`, `resources/js`, a code file
and a copied library with its own `index.html` in `public/`, and a Node.js
program in `chat/`. Expected: one box for the app, one for the program, and
no website for the library. **ruby-rails-vite.** A Rails app that builds
with Vite. Expected: one box.

**php-descriptions**, **php-class-names**, **php-read-in-part.** One case
for each step of 31b (the attributes, only tags, `Class Order`, `Orders
Model`, a licence block, `//`, `{@inheritdoc}`, two classes, no class) and
of 31c (`use` with `as`, a group, `\Order`, `namespace\Order`, two folders
for one prefix, the longest prefix, `psr-0` with `_`, a classmap, a
real-time facade, a class of `vendor/`); a file with `list:` (no entry), a
file with a real error in a method, a `composer.json` with an error.

**services-php.** Six small Apps: AWS with only `Aws\Sqs`; `ext-redis`; `PDO`;
the engine by each step; a package in `require-dev` only; an
`.env.example` with `DB_CONNECTION=pgsql` and invented secrets, beside a
`.env` with another engine. No expected file holds a value of a secret, and
the engine of `.env` never shows.

# The tests

- **Apps:** each step, each word, each second sign; a package that names
  `laravel/framework`; a tools-only manifest; the skeleton texts.
- **Kept and left out:** each row of 31b; `app/Factories` stays;
  `LabTest.php` stays; a file that `require` brings back.
- **Class names:** each kind of reference; each step of the resolution; a
  property test: the facts of a file do not depend on the files before it.
- **The JavaScript join** (31a): the build commands, a Vite website beside
  a Laravel app that stays an App, a Rails app with Vite, a repository
  with Vite and no PHP (no change).
- **Descriptions:** each case; an entry of the description file wins over a
  PHPDoc block; `describe --import` copies a block and not `Class Order`.
- **The hash of the code:** each row of the table of 31b: a new PHPDoc
  block, a `#` comment and a comment after code give the same hash; a
  changed attribute, `declare`, string or HTML gives another; a file with
  an error and a Blade file use all their bytes.
- **The parse child:** the limits, `list:`, an error in a method against
  an error at the top level, a stopped child.
- **Sameness** (02a) and the **speed** (below).
- **Real public repositories** (read only, never in the repository): one
  Laravel, one Symfony and one CakePHP app and one library. The worker
  reports the Apps, the number of lines, the parts with no description and
  the time, and looks at the map as a person: is it their app?

# The data

- **The fact `class-name`** of a relation and **the fact `default-of`** of a
  database are new values of closed lists of 02b. So the map data gets the
  next `format` and the snapshot the next version, after those of
  `0.1.0-alpha.19` (02c, D575). The share service and
  the view learn its word: `class`. The text of `constant` in 02b also
  names a framework convention, a function and a plain `require` of PHP.
- The kinds `php-app`, `php-folder` and `php-file` are new; the list is open.
- **The committed map** of a repository with PHP changes on purpose. The
  README and the CHANGELOG say so, and name the platforms that are covered
  and not covered (31g, "Out of scope").

# The order of work

The build of release A starts when `0.1.0-alpha.19` is merged into
`development` (the owner, 2026-12-23), on a branch from it. Each slice ends
with a commit and with `cargo xtask ci` that passes. The tests of a slice
are in the same commit; no slice leaves a test for a later one.

| # | Slice | It is done when |
| --- | --- | --- |
| 1 | **The grammar.** The crate `ikarita-reader-php` with `tree-sitter-php`, built with Rust 1.89, and the parse child with the argument `php` | The binary is measured. The limit is in "Size and speed" |
| 2 | **The parse.** Declarations, `use`, references, `require`, functions and comments of a file; the limits; the rule of errors with `list:` | The unit tests of each form and `php-read-in-part` pass |
| 3 | **The Apps.** `composer.json`, the five steps, the words, the tags, the skeleton texts; `PHP` leaves the table of the core | `php-monorepo` shows the right Apps |
| 4 | **The parts.** Folders and files, kept and left out, the quiet line, the known folders, the static folder | The parts of `php-library-plain` and `php-website-plain` are right |
| 5 | **The class lines.** The fact `class-name` with the next `format`, the resolution, the base classes, `require`, the functions, the packages of the repository | `php-class-names`, `php-laravel-shop` and `php-symfony-desk` have their lines |
| 6 | **The descriptions.** The PHPDoc rules, the name that repeats, the hash of the code without comments | `php-descriptions` and the tests of the hash pass |
| — | **Checkpoint 1: pictures** (below) | The lead looked at them, in place of the owner (the owner, 2026-12-24) |
| 7 | **The names of CakePHP** | `php-cakephp-library` has its dashed lines |
| 8 | **One box with the JavaScript** (31a, D556) | The Laravel and Symfony examples have one box; each `ruby-rails-*` example is as before |
| 9 | **The services.** The catalog rows, the engine with its note, `.env.example`, the variables | `services-php` passes |
| 10 | **The end.** The speed test, the skill, the committed map of ikarita, the README, the CHANGELOG, the guide, the rows of 02b, 02c, 03a, 16d, 19a, 21b and 28a | All tests pass, also the browser tests in three engines; the real public apps are checked |

**Checkpoint 1.** The worker makes PNG pictures **in ink only**, at desktop
width and at 390 px, and looks at each one first. They are saved outside
the repository. They show:

1. `php-laravel-shop`: the first picture, the App opened, `app/Http/Controllers`
   opened, and the card of `Order.php` with its description
   and "Used by";
2. `php-symfony-desk`: the App opened;
3. one public Laravel app and one public library: the App opened. This
   shows if a real app has too many lines.

At this point the pictures have no service, no database and no dashed line
of CakePHP, and the JavaScript is still a box beside the App. The report
says so. The question is: "Do you recognise the app, and can
you see what a change of a model can break?"

# Size and speed

- **The binary:** the limit for release A is **2.0 MB** in all (the lead,
  2026-12-24, D603). Measured after slice 6: 1.53 MB more (17 649 344 to
  19 175 008 bytes). The tables of the grammar are 1.09 MB of it (31a), and
  no code of ours can make them smaller. So the first limit of 1.5 MB left
  too little for the reader. Measured after slice 10: **1.66 MB** more
  (17 649 344 to 19 308 688 bytes).
- **The page:** the words of two facts, `class` and the note of the
  default: less than 300 bytes (an estimate). The limit of D162 holds.
- **The speed** (D318): a new speed test of 1 000 files of 5 KB in one
  Laravel app that name each other: at most 1 second in the release build
  on the computer of the measures of 19a. It runs alone (D495), and in the debug build it compares two sizes and the other languages (D800, 16b).
  Built in `tests/speed/php.rs`. Measured on 2026-12-24: **0.87 to 0.89 s**
  in the release build (1.10 s in the first run), 1.4 s in the debug build.
  The measures of releases B and C are in 31e and 31f.
- A large public Laravel app has 2 213 kept files; a large CakePHP app
  about 2 000. Both are far under the limit of 20 000.

# The risks

| Risk | What reduces it |
| --- | --- |
| **Too many lines.** The large Laravel app has more than 10 000 solid lines | The folder map (20a) shows one line for each pair of folders; the base classes have no line (D571). Checkpoint 1 shows a real app to the owner before the rest of the work |
| **The engine is only a default** and the server uses another | One engine, not five, with a note on its card and an entry |
| **The label or the description of a skeleton** | The fixed list (D555); a test for each text |
| **The change of the JavaScript join** also touches Rails | The tests of `ruby-rails-*`, and one new case with Vite |
| **The grammar refuses new syntax** (`list:` today) | D558 keeps the facts of the rest of the file; the entry says it |
| **A framework changes its folders** (Laravel 11 did) | Composer gives the folders (D560); the words are only labels |
| **An old app** (Laravel before 5, Symfony 3, CakePHP 2, no Composer) | It gets the plain rules of a `PHP website`, not the words |
| **Two copies of shared code** (YAML, plural rules) | D586: the code moves to one shared place before release B |

# Related

- [The Apps](/spec/31a-php-reader.md), [inside](/spec/31b-php-inside.md), [relations](/spec/31c-php-relations.md)
- [The examples of Ruby](/spec/27d-ruby-examples.md)
- [The map data](/spec/02c-map-data.md)
