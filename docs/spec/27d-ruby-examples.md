---
type: Spec
title: "ikarita spec 27d — the Ruby reader: examples, tests, data, order of work, size and speed"
description: "The made-up example repositories of release A of the Ruby reader (a Rails app, a plain gem, a Rails engine in the same repository, a Sinatra app, loose scripts and a Homebrew formula, a Go command line beside a Rails app, descriptions, constants, errors, services), the tests of the same kinds as the other readers, the change of the map data and of the committed map, the order of work, the size and the speed goal. The fourth of five files on the Ruby reader."
tags: [ikarita, spec, ruby, issue-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T02:58:41+09:00" }
verified: { by: "human:adusingi", at: "2026-12-19T12:58:00+09:00" }
---

This file is the fourth of five files on the Ruby reader (release A). All
examples are made up and public, in `testdata/examples/`, in the form of
19e: `repo/` and `expected/` (`map.json`, `places.json`, `impact.json`,
`docs/`). The owner has no plain gem of their own, so the plain gem case
is tested only with these examples (D413).

# The example repositories

**ruby-rails-shop.** A Rails app in the root folder. `Gemfile`: `rails`,
`pg`, `puma`, `turbo-rails`, `stimulus-rails`, `jsbundling-rails`,
`stripe`, `aws-sdk-s3` with `require: false`, `sidekiq`; `group
:development, :test` with `debug`; `group :test` with `capybara`.
`config/application.rb`: `# The shop: orders, payments and receipts for
small sellers.` · `module Shop` · `class Application < Rails::Application`
· `config.autoload_lib(ignore: %w[assets tasks])`. `config/database.yml`
with `adapter: postgresql` and `<%= ENV["DATABASE_URL"] %>`.
`config/initializers/stripe.rb` with `ENV.fetch("STRIPE_SECRET_KEY")`.
Files:

- `app/models/application_record.rb` (`class ApplicationRecord <
  ActiveRecord::Base`, `primary_abstract_class`);
- `app/models/order.rb` (`# frozen_string_literal: true` · (empty) · a
  `#` description · `class Order < ApplicationRecord` · `include
  Priceable` · `belongs_to :customer`);
- `app/models/customer.rb` (no comment);
- `app/models/concerns/priceable.rb` (`module Priceable`, `extend
  ActiveSupport::Concern`);
- `app/controllers/application_controller.rb`;
- `app/controllers/orders_controller.rb` (`Order.find`,
  `Billing::Refund.new`, `ReceiptJob.perform_later`);
- `app/services/billing/refund.rb` (`module Billing` · `# Gives the money
  back through Stripe.` · `class Refund` · `Stripe::Refund.create` ·
  `Order`);
- `app/jobs/receipt_job.rb` (`class ReceiptJob < ApplicationJob`,
  `Aws::S3::Client.new`);
- `lib/tax_table.rb` (`require "json"`; used by `order.rb`);
- `app/javascript/controllers/cart_controller.js`, `package.json`
  (`"name": "app"`, a script `esbuild app/javascript/*.* …`,
  `@hotwired/stimulus`, devDeps `esbuild`): no App of its own, its parts
  are in the Rails app (D423);
- `app/views/orders/show.html.erb`, `lib/tasks/orders.rake`,
  `db/migrate/20260101000000_create_orders.rb`, `db/schema.rb` (`# This
  file is auto-generated …`), `test/models/order_test.rb`, `bin/rails`,
  `HomebrewFormula/shop.rb`.

Expected: `ruby-app:.` with the label `.` (the page shows the name of the
repository, D427) and the fact `module` `Shop`, the word `Rails app`, the
output `website`, tags `pg`, `rails`, `sidekiq`, `stimulus-rails`,
`turbo-rails`, `jsbundling-rails`, and the description of
`config/application.rb`; the folders `app`, `app/models`,
`app/models/concerns`, `app/controllers`, `app/services`,
`app/services/billing`, `app/jobs`, `lib` and the 9 file parts; the
dashed `constant` lines `orders_controller.rb` → `order.rb`,
`refund.rb`, `receipt_job.rb`; `order.rb` → `priceable.rb`,
`tax_table.rb`; none to a base class of the app, but the fact
`base-class` on `order.rb`, `customer.rb`, `orders_controller.rb` and
`receipt_job.rb` (D424); `refund.rb` → `order.rb`; none from
`belongs_to` (release B); the services Stripe (declared from the App,
used from `refund.rb`), S3 storage (used from `receipt_job.rb`), Redis
(declared `sidekiq`), the database PostgreSQL (declared `pg`; used from
`application_record.rb` with the schema `config/database.yml`); the
variables `STRIPE_SECRET_KEY` (from the App) and `DATABASE_URL` is not a
fact (a YAML file); no declared fact for `debug` and `capybara`; the
quiet line counts the test, the migration and `db/schema.rb` (scripts:
the folder rule comes first), the formula (packaging) and the Ruby files
of `config/` (configuration); the JavaScript App `js-app:.` (`app`) beside
it, as today (open point 2).

**ruby-gem-plain.** A gem with a command: `tidy-csv.gemspec` (`summary`
`Reads messy CSV files and writes clean ones.`, `executables =
["tidy-csv"]`, `bindir = "exe"`, `add_dependency "thor"`,
`add_development_dependency "rspec"`); `Gemfile` with `gemspec`;
`lib/tidy/csv.rb` (a description above `module Tidy` / `module Csv`;
`require_relative "csv/reader"`, `require_relative "csv/version"`);
`lib/tidy/csv/reader.rb`, `lib/tidy/csv/writer.rb` (`Reader.new` inside
`module Tidy; module Csv`), `lib/tidy/csv/version.rb`;
`exe/tidy-csv` (no extension, `require "tidy/csv"`); `spec/reader_spec.rb`;
`bin/console`. Expected: the word `command-line program`, the label
`tidy-csv`, the box text = the summary; exact `import` lines
`csv.rb` → `reader.rb`, `version.rb` and `exe/tidy-csv` → `lib/tidy/csv.rb`
(by the load folder `lib/`); the dashed line `writer.rb` → `reader.rb`;
the tag `thor`; no fact for `rspec`.

**ruby-rails-engine.** A Rails app in `app-host/` (no `.` App) and an
engine gem in `gems/accounts/` (`accounts.gemspec`, `lib/accounts.rb`,
`lib/accounts/engine.rb` with `< ::Rails::Engine`,
`app/controllers/accounts/sessions_controller.rb`,
`app/services/accounts/magic_link.rb`,
`lib/generators/accounts/install/templates/initializer.rb`). The Gemfile
of the host has `gem "accounts", path: "../gems/accounts"`. A controller
of the host names `Accounts::MagicLink`. Expected: two Apps on level 1;
the words `Rails app` and `Rails engine`; the exact
`package-dependency` host → engine at the line of the `gem` call; the
dashed line from the host controller to `magic_link.rb`; the generator
template left out (`generated`).

**ruby-rack-sinatra.** `config.ru` (`# The public API of the price
list.` · (empty) · `require_relative "app"` · `run PriceApi`), `app.rb`
(`class PriceApi < Sinatra::Base`), `lib/prices.rb`, `Gemfile` with
`sinatra`. Expected: the word `Sinatra app`, the App description from
`config.ru`, `config.ru` is no part (an own file), `app.rb` → `lib/prices.rb`.

**ruby-loose-and-formula.** A Go repository (`go.mod`, `main.go`) with
`Formula/tool.rb` (a Homebrew formula), `scripts/release.rb` and
`tools/backup.rb` (no Gemfile). Expected: no Ruby App; the formula is not
counted; one entry `Ruby files outside a Gemfile, a gemspec and a Rack
app` for `scripts/` and one for `tools/`; `Ruby` is not in `Languages
that the map cannot read`.

**ruby-rails-esbuild** (D423). A Rails app in the root folder with
`package.json` (`"name": "app"`; scripts `esbuild app/javascript/*.* …`,
`bin/rails tailwindcss:build`, `node --test …`; `@hotwired/stimulus`,
`@twilio/voice-sdk`), `app/javascript/application.js` and
`app/javascript/controllers/phone_controller.js` (imports
`@twilio/voice-sdk`), a model and a controller. Expected: one App
`ruby-app:.`; no `js-app`; `js-folder:app/javascript` with the word
`browser code` inside `ruby-folder:app`; the tag `@hotwired/stimulus` and
`package.json` on the Rails app; the line `package` from the Rails app and
from `phone_controller.js` to Twilio; the words `Rails models` and
`Rails controllers`.

**ruby-rails-node-program** (D423). A Rails app with
`config/importmap.rb` and `app/javascript/`, beside a `package.json`
`trip-planner-agent` with the script `node agent/server.js` and
`@ai-sdk/openai`. Expected: the JavaScript App `trip-planner-agent` with
the folder `agent` and its line to OpenAI; `app/javascript` with the word
`browser code` inside the Rails app.

**ruby-rails-importmap** (D423, D424). A Rails app with
`config/importmap.rb` and `app/javascript/` and no `package.json`, and
`app/channels/` with `ApplicationCable::Connection`,
`ApplicationCable::Channel` and `NotesChannel < ApplicationCable::Channel`.
Expected: `app/javascript` with the word `browser code` inside the Rails
app; no line from `notes_channel.rb` to `channel.rb`, and the fact
`base-class` `ApplicationCable::Channel` on it; the word `Rails channels`.

**mixed-rails-go-cli.** `ruby-rails-shop` in small, plus `cli/go.mod`
and `cli/main.go`. Expected: `ruby-app:.` and the Go module `cli` both on
level 1, each with its own files; no line between them.

**ruby-descriptions.** One App with a file for each case of 27b: a magic
comment then a description; a `# rubocop:disable` line between the
comment and `class` (no description); an empty line between (none); the
own class inside `module Admin` with the comment above the inner class; a
compact `class Admin::Report`; a comment above the namespace module only
(step 3); a YARD block with `@param` (the text stops); a divider; a
script with a top comment and an empty line; `# :nodoc:`; a namespace
file `app/services/billing.rb` that describes the folder
`app/services/billing`; a gem whose gemspec has only `description`.

**ruby-constants.** The rules of the resolution: a nesting that wins
over the top level; a compact class that does not see its outer module;
`::Order`; the longest prefix (`Billing::Refund::Error`); a namespace
module opened in three files (no line to it); `HTTPClient` against
`http_client.rb`; two matching names (`foo_bar.rb`, `foobar.rb`); a
constant of a gem of outside; a constant that only an ancestor gives (no
line; the general entry); two Rails apps with a `User` each (no line
between them).

**ruby-new-forms.** A small Rails app with the two forms of D895: a
controller whose methods have one line and call with no parentheses, and a
helper that gives on a block with no name and then calls Sentry. No file is
read in part.

**ruby-rails-services.** A Rails app with each kind of service (33f, D898): Stripe
with a call, Google sign-in and S3 only in the settings, Facebook sign-in and
Twilio only in the Gemfile. `config/storage.yml` also has a service that
production does not choose: it is not on the map.

**ruby-rails-mounts.** A Rails app in the root folder that mounts its own engine
in `gems/members`, beside a Go program and a small website. The page opens at the
Rails app (D899).

**ruby-read-in-part.** A file with a syntax error after a reference; a
file that is not UTF-8; a Gemfile with an error after two `gem` lines; an
`eval_gemfile`; `require File.join(__dir__, "x")`; a `require_relative`
of a missing file.

**services-ruby.** Two Rails apps. `api/`: `config/database.yml` with
`postgresql` and `sqlite3` (two relations from `application_record.rb`,
with the schema), `pg` and `sidekiq` (PostgreSQL and Redis from the App,
Redis from `receipt_job.rb` by `Sidekiq::Job`), the variable
`RECEIPT_FROM`. `admin/`: no `config/database.yml` (the entry `database
packages that do not name their engine` at `application_record.rb`),
`sequel` (target `-`, the entry at its `gem` line), `require
"aws-sdk-s3"` with `require: false` (S3 from the App and from
`export.rb`), `stripe` in `group :test` only (no declared fact, but the
line from `export.rb`), and `ENV[archive_key]` (the entry `environment
variables with a name that is not a fixed text`).

# The tests

- **The Apps** (unit): each step and word; a Gemfile with only tools (no
  box); a gemspec in `templates/`; two gemspecs in one folder; the label
  rules; a `.rb` file under a crate (no Ruby part).
- **The Gemfile and gemspec as data**: each block form; `path:`; groups;
  a non-literal name; `eval_gemfile`; a broken file.
- **Kept and left out**: each row of the tables of 27b; a left-out file
  that `require_relative` brings back; a test that it does not.
- **Descriptions**: each step of 27b and each case of `ruby-descriptions`;
  the App, gem, folder and Rails app rules; `above` and `from` of
  `GET /top`; each hook and CI line; the template view with Ruby only.
- **Relations**: each form of `require`; each step of the resolution;
  the match of a segment; the index from paths and from declarations;
  the owner rule; `package-dependency` by `path:` and by name.
- **Services**: each declared and used form; the `lib` constant; a
  constant of the app that has the name of a gem (no service); the
  adapter scan; variables in `app/` and `config/`; the catalog test of
  21b with `rubygems` and its `lib`.
- **The parse child**: limits, the token count, a file with an error, a
  stopped child; a property test that the facts of a file do not depend
  on the files before it.
- **Sameness** (02a): each example after a second run and in another
  folder.
- **Speed**: below.

# The data

- **The fact `constant`** is a new value of the closed list of 02b, so
  `format` of the map data grows to 5 (02c, D412). The share service and
  the view learn its word: `a constant name in Ruby code`.
- The kinds `ruby-app`, `ruby-folder`, `ruby-file` are new; the list of
  kinds is open (02c).
- **The committed map** of a repository with Ruby changes on purpose:
  new pages, Ruby leaves `Languages that the map cannot read`, new
  services. The README of ikarita and the CHANGELOG say so.

# The order of work

1. Build `tree-sitter-ruby` 0.23.1 with Rust 1.89 and measure the binary.
   Stop and report when it fails.
2. The parse child request for Ruby: declarations, references with their
   nesting, requires, comments; limits; a file with an error.
3. The Apps, words, outputs, tags; the Gemfile and gemspec as data; the
   core table of languages.
4. Folders and files, kept and left out, the quiet line; `ruby-gem-plain`,
   `ruby-rack-sinatra`, `ruby-loose-and-formula`.
5. `require`, the index, the resolution; `ruby-constants`,
   `ruby-rails-shop`, `ruby-rails-engine`, `mixed-rails-go-cli`.
6. Descriptions, the template rule, `GET /top`, hook and CI lines,
   `AGENTS.md`, the skill; `ruby-descriptions`.
7. Packages, Active Record, variables, the catalog rows;
   `services-ruby`.
8. The speed test, the committed map of ikarita, README, CHANGELOG, the
   rows of 19a (reader order), 21b, 23a, 02b, 02c, 03a, 03g, 16d.

# Size and speed

- **The binary**: about 2.1 MB more (estimate, 27a), one new library
  (`tree-sitter-ruby`, MIT, already allowed by 16d).
- **The page**: the word of the new fact and `form: ruby`: a few hundred
  bytes.
- **The speed** (D318): a generated tree of 1 000 Ruby files of 5 KB in
  one Rails app (models, services, controllers that name each other in
  nested modules): `ikarita map` in at most 1 second, on the computer of
  the measures of 19a.
- **Measured in release A**: the binary is 2.6 MB larger (13 889 888 to
  16 506 416 bytes). The speed test (`tests/speed/ruby.rs`)
  makes 1 000 files of about 5 KB; `ikarita map` of the release build
  takes 0.64 s. The first build took 1.35 s: the walk asked tree-sitter
  for the parent of each node, and tree-sitter finds it from the root.
  The walk now keeps the kinds of the parents in a stack.
- **Measured in release B** (27e): the speed test also makes
  `config/routes.rb` with a namespace and a resource with a member route
  for each controller (2 997 routes), two views for each controller and
  a `belongs_to` in each model. `ikarita map` of the release build takes
  about 0.86 s on a loaded computer (0.73 s to 1.02 s; the same tree
  without routes and views: 0.73 s to 0.82 s on the same computer).
- **The requests of many files** (D490, until 0.1.0-alpha.48; now 03e,
  D1100): the 1 000 files go to the parse child in 20 requests, not 1 000, and the map is the same byte
  for byte. Each request waits for the child, so on a busy computer
  each round trip waits for a free processor. With 14 busy processes on
  a computer of 10 cores, `ikarita map` of the speed test takes 0.93 s
  in place of 1.48 s (release build) and 1.20 s in place of 1.90 s
  (debug build). On an idle computer the time does not change (0.69 s
  release, 0.89 s debug). The CI job on macOS Intel runs the tests on
  a slow, busy runner, where the round trips cost most.
- **The speed test** (D495, D800): it runs alone, in the test binary of the
  speed tests, and compares the work of Ruby with two sizes and with the
  other languages (16b, "The speed tests"). It had a limit of 15 seconds
  before (D496). On the shared runner of macOS
  x86-64 it took 32.6 seconds next to the tests of the commands, and
  passed on the same code 30 minutes before. Alone, `cargo test` of the
  debug build takes 0.97 s on a computer of 10 cores; next to the tests
  of the commands, 4.0 s.
- **The page in release B**: 345 bytes more (170 821 to 171 166 in the
  mode `local`): the word of an association, and a break only after a
  `/` in a route and a place (D444). The example
  `ruby-rails-routes` (made-up names) shows each form of 27e.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D412 | The data |
| D490 | Size and speed |
| D413 | The example repositories (the plain gem only in testdata) |
| D318 | Size and speed |
| D495 | Size and speed |

# Related

- [The Ruby reader](/spec/27a-ruby-reader.md), [inside](/spec/27b-ruby-inside.md), [relations](/spec/27c-ruby-relations.md)
- [The JavaScript examples](/spec/19e-js-examples.md)
- [The map data](/spec/02c-map-data.md)
