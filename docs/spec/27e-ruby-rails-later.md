---
type: Spec
title: "ikarita spec 27e — the Ruby reader after release A: routes, views and associations (B); jobs, addresses and the import map (C)"
description: "The draft of the two later Ruby releases: release B reads config/routes.rb into REST entry points on the controller files, lists the views of a controller as its pages and draws the model associations, with one fixed copy of the English inflection rules of Rails; release C reads the declared schedules (Solid Queue recurring.yml, sidekiq-cron, whenever) as jobs, finds services by address in Ruby code, reads config/importmap.rb for the JavaScript reader, and lets a Rails app serve the calls of its own JavaScript. What stays out of all three releases. The fifth of five files on the Ruby reader."
tags: [ikarita, spec, ruby, issue-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-26T04:45:00+09:00" }
verified: { by: "human:adusingi", at: "2026-12-19T12:58:00+09:00" }
---

This file is the fifth of five files on the Ruby reader. It needs release
A (27a to 27d). It is less detailed than 27a to 27d: each release gets
its own pair of files (as 21a to 21d, 22a to 22d) after the owner accepts
release A.

# Release B: the entry points of Rails and the associations

**Built** on the branch `feat/ruby-b` (2026-12-19), as this section
says, with the details of D444 to D451. The code is in
`crates/reader-ruby/src/` (`inflections.rs`, `routes.rs`, `views.rs`,
`entry_points.rs`, `associations.rs`). The example
`testdata/examples/ruby-rails-routes` shows each form of the table below.

## The inflection rules (D414)

Routes and associations name a class by a word: `resources :orders` is
`OrdersController`, `resource :profile` is `ProfilesController`,
`has_many :line_items` is `LineItem`. The reader holds one fixed copy of
the default English rules of Active Support (plural, singular, irregular,
uncountable) in one file, with a test against the table of Rails. It
also reads, as data, the literal calls `inflect.irregular "a", "b"`,
`inflect.uncountable "a"` and `inflect.acronym "A"` in
`config/initializers/inflections.rb`. A rule with a regular expression is
not read; the entry `inflection rules that the map cannot read`, at its
line. As built: the copy also reads a literal `inflect.plural` and
`inflect.singular` whose rule is a fixed text or a simple regular
expression (groups, `|`, `[…]`, `^`, `$`, `?` after a group, `/i`); only
the other rules give the entry.

## The routes (D415)

The reader reads `config/routes.rb` of each Rails app and Rails engine,
and each `config/routes/<name>.rb` that a `draw :name` names, as data.

| Form | Gives |
| --- | --- |
| `get`, `post`, `patch`, `put`, `delete` with `"path" => "c#a"`, `"path", to: "c#a"`, or `:action` inside `member`, `collection`, a resource or `controller … do` | one route |
| `match "path", to: "c#a", via: [ … ]` | one route for each method; `via: :all` gives `ANY` |
| `root "c#a"`, `root to: "c#a"` | `GET /` |
| `resources :x` | `index`, `new`, `create`, `show`, `edit`, `update` (`PATCH` and `PUT`), `destroy`, with `only:` and `except:` (a symbol or a list) |
| `resource :x` | the same without `index` and with no `:id`; the controller is the plural (`ProfilesController`) |
| `controller:`, `path:`, `param:`, `module:`, `shallow: true`, `on: :member` / `:collection` | as Rails |
| nested resources | `/orders/:order_id/lines` |
| `namespace :admin` | the path `/admin` and the controller folder `admin/` |
| `scope "path"`, `scope path:`, `scope module:`, `controller :x do`, `constraints`, `defaults` | as Rails; a block that adds nothing passes through |
| `concern :name do … end` and `concerns: [ … ]` | the routes of the concern, where it is used |
| `with_options only: :index do`, also `with_options … do \|own\|` (D953) | its options go to each call in the block. An option of the call wins, and the one of an inner `with_options` wins over the outer one. `concerns:` is an option too. The options do not go into the routes of a concern or into a file of `draw` |
| `scope only: …`, `namespace :x, except: …` (D953) | the actions of each resource in the block that names none |
| `if` / `unless` around routes (for example `Rails.env.development?`) | both branches: the map shows the code |
| the option `path:` of a verb (`post :trailer_audio, path: "trailer-audio"`), `via: [:get, :head]` | the written path; `HEAD`, `OPTIONS` (D446) |
| a call with a block that the reader does not know (`authenticate :user do`, `devise_scope`), a loop `%w[a b].each do` | its block passes through (D445) |

- **The item:** an entry point of the interface `rest`, label
  `<METHOD> <path>` with the path as Rails writes it (`/orders/:id`; no
  `(.:format)`), pattern `rails-route` (03c).
- **The owner** is the controller file
  `app/controllers/<module>/<name>_controller.rb` of the same App, found
  with the index of 27c. The **place** is the line of `def <action>` in
  that file, else the line of its `class`. Reason: a Rails developer opens
  the action, and a change of the action can break the route (D14).
- A route whose controller is not a kept file: no item; the entry
  `routes whose controller is not on the map`, at the line of the route.
- `to: redirect(…)`, a lambda, a Rack app: no item, no entry.
- **A part of the path that is not a fixed text shows as `…`** (D656, as
  PHP; before `0.1.0-alpha.22` such a route had only its entry): a loop
  variable gives `GET /…`, `scope ENV["ROOT"]` gives `GET /…/orders`. The
  entry `routes whose path is not a fixed text` stays, at its line. A route
  whose controller is not in the text either has only the entry.
- `shallow` follows Rails: the member routes of a nested resource drop
  the parent; only the paths of the namespaces and `shallow_path:` stay;
  never under a singular resource (D446).
- A route of an engine keeps the path that the engine writes; the mount
  says where the engine is (D447).
- A route of the host whose controller is not in its App finds the one
  controller file of that name in a Rails engine of the repository (the
  index of 27c of each engine). Two or more matches: no item, and the
  entry `routes whose controller is not on the map` (D451).
- **`mount`** (`mount Accounts::Engine => "/accounts"`, `at:`): one item
  `ANY /accounts/*` on the engine App, at the line of its `class Engine`,
  when the constant is a Rails engine of the repository; else on the
  Rails app at the line of `mount`, with pattern `rails-mount`.
- **A method of a gem** (`devise_for`, `passwordless_for`,
  `use_doorkeeper`) and each other call that adds routes: no item; the
  entry `routes that a gem adds with a method`, at its line.
- The line of 22c from a website to its API works with these routes: a
  segment `:id` is dynamic (22c already knows `:x`).
- **On the page:** the card of a controller file lists its routes and its
  views in `Entry points and pages` (badges `REST` and `Page`), as the
  routes of a Worker and the pages of Nuxt; the card of the Rails app and
  of a folder lists those of the parts inside. A label and a place break
  only after a `/` (D444). Each route is one item; `PATCH` and `PUT` of
  `update` are two.
- **The limit:** at most the `Budget` of the pattern `rails-route` (03c)
  per App; the rest gives the entry of the limit.

## The views as pages (D416)

Each file `app/views/<folder>/<name>.<format>.<handler>` (`.erb`,
`.haml`, `.slim`, `.jbuilder`, `.builder`) whose folder names a kept
controller or mailer file (`app/views/orders/` → `orders_controller.rb`;
`app/views/order_mailer/` → `order_mailer.rb`) is a page of that file:
label `orders/show.html.erb`, pattern `rails-view`. A partial (`_form`)
and a layout are no page. A view of no controller is no page. The content
of a template is not read (no `render`, no link). As built: a view with
no format (`show.erb`) is a page too, and a view in a folder of a gem
controller (`devise/`) is no page (D448).

## The associations (D417)

In a kept model file, each `belongs_to`, `has_one`, `has_many` and
`has_and_belongs_to_many` with a symbol gives a constant name:
`class_name: "X"` when it is a fixed text; else the singular of the
symbol for `has_many` and `has_and_belongs_to_many`, else the symbol, in
camel case. The name resolves as a reference of 27c, in the nesting of
the call. The relation has the fact `constant` (dashed), with
`found.name` = the call as written up to the symbol
(`belongs_to :customer`). `polymorphic: true` gives nothing; `through:`
gives the target of its own name. In the research, these lines add about
160 model → model lines that no constant gives.

As built: an association line says only its call on the card and on the
markdown page (`approximate: has_many :line_items`), not `constant`
(D444). Two models with several associations, or with an association
and a constant, have one relation with one item of `found`: the one at
the lowest line (D449).

# Release C: jobs, addresses and the import map

**Built** on the branch `feat/ruby-c` (2026-12-19), as this section
says, with the details of D470 to D482. The code is in
`crates/reader-ruby/src/` (`jobs.rs`, `parse/address.rs`,
`services.rs`), `crates/reader-js/src/importmap.rs` and the case `Rails
app` of the servers of the core (`calls.rs`). The example
`testdata/examples/ruby-rails-jobs` (made-up names) shows a task of
Solid Queue, a whenever job, three Ruby calls by address, the pins of
an import map and two `fetch` lines to the routes of the Rails app.

## Jobs from declared schedules (D418, D206)

Only a schedule that a configuration file declares is a job (D206). The
job → code direction and the `runs` fact are those of 21c.

| Source | When | One job for each | Kind and word | Label |
| --- | --- | --- | --- | --- |
| `config/recurring.yml` (Solid Queue) | a Rails app | task key, over all environments | `recurring-task`, `recurring task` | the key |
| `config/schedule.yml` or `config/sidekiq.yml` `:scheduler:` / `:schedule:` | the App names `sidekiq-cron` or `sidekiq-scheduler` | key | `sidekiq-cron`, `Sidekiq cron job` | the key |
| `config/schedule.rb` (whenever) | the App names `whenever` | `every` block with a literal time | `whenever-job`, `whenever job` | the time as written (`1.day, at: "4:30 am"`) |

- **Facts:** `schedule` (as written; Solid Queue also writes `every
  hour`), `environment` (`<env>` for each environment that has the key),
  `class` or `command`, the file. No UTC word: the time zone is the app's.
- **The relation `runs`** (exact) goes to the owner of the `class` name
  (27c index); for a `command`, a `runner "X.y"` or a `rake` task, to the
  App. A class with no owner: the entry `jobs whose code is not on the
  map` (21c).
- **The reader of YAML:** `recurring.yml` and `schedule.yml` are block
  mappings of plain or quoted texts. A small reader of this subset, with
  the line of each key, is enough; a file with anchors, flow forms or
  `<%` gives the entry `job files that cannot be read` (as D228). No YAML
  library (16d).
- Not a job: a `perform_later` in code (a constant relation already), a
  queue of `sidekiq.yml` with no schedule, `good_job` cron in Ruby code
  (the entry `job schedules in code`).

As built:

- The facts are `local-schedule`, `environment`, `class`, `command` and
  `schedule-file`, in this order (02a). `local-schedule` has the word
  `schedule` with no `(UTC)`: the fact `schedule` of a Cloudflare cron
  trigger and a Vercel cron job keeps `schedule (UTC)` (21d, D478). The
  core and the view know the difference from the name of the fact,
  never from the kind (D204). The page writes `Schedule`, `Class`,
  `Command` and `Schedule file`.
- A label that two Apps have for the same kind gets `@<folder>` in its
  stable name (as 21c).
- The YAML reader also reads a one-line flow form (`args: [1, 2]`), a
  block sequence and a block text as a value that it does not use: they
  are common in a schedule of sidekiq. A tab in the indent, a
  multi-line flow form or plain text, an anchor, an alias, a merge key,
  a tag, `<%` and a second document give the entry (D470).
- sidekiq: the schedule is the first of `cron`, `every`, `at`, `in`,
  `interval`; a job with no `class` whose key starts with a capital
  letter runs the class of that name, as sidekiq-scheduler does (D471).
- whenever: one job for each distinct time; the commands of the `every`
  blocks with that time are the facts `command` (`runner
  "Report.daily"`, `rake "cache:clear"`). An `every` whose time is not a
  literal (a variable, a call) and the gem `good_job` in the `Gemfile`
  give the entry `job schedules in code`, at the line (D476).
- The entry `jobs whose code is not on the map` comes once for each
  job, at its first declaration, when its class has no owner (D477).

## Services by address (D419)

The address rule of 22a gets the Ruby forms:

| Item | Ruby |
| --- | --- |
| Request names | `get`, `post`, `put`, `patch`, `delete`, `head`, `request`, `get_response`, `post_form`, `start` (as `Net::HTTP.start`), `new` of `Net::HTTP::Get`, `Post`, `Put`, `Patch`, `Delete`; `open` of `URI` |
| A head through a call | `URI("…")`, `URI.parse("…")`, `URI.join("…", …)` give the head of their first argument |
| An option of a client | the key `url:`, `base_url:`, `base_uri:` of a call (`Faraday.new(url: …)`), and `base_uri "…"` in a class body (HTTParty) |
| A template | `"#{BASE}/v1/x"`: the head of `BASE` |
| A binding | a local variable or a constant of the same file, at most 4 names in a chain |

In the research, OpenAI, Anthropic and a mail API are reached only by
`Net::HTTP` and an address: no gem names them.

As built:

- The walk of the addresses is a second walk of the tree, only for a
  file whose text holds `://`: the other files cost nothing.
- Each name that starts with `fetch_` is a request name, as in the rule
  of Rust, and `Net::HTTP::Head` is a request class (D473).
- `ENV.fetch("NAME", "https://…")` has the head of its default (D472).
- The key `url:` is an option of a client only in a call of `new`
  (`Faraday.new(url: …)`): in another call, such as the TwiML address of
  a phone call, it is a value that a service opens (D475). `base_url:`
  and `base_uri:` count in each call.
- A binding is also the default of a parameter (`def list(url =
  "https://…")`, `url: "https://…"`). A constant is a binding of the
  whole file; a local variable or a parameter only of its method (D481).
- The address goes from the part that owns the file, as a gem of 27b
  (a file of `config/` gives it to the App). A part gives one address
  for each host, at its lowest line; a host that is not a fixed text gives the entry
  `addresses whose host is not a fixed text` (22a).

## The import map (D420)

The JavaScript reader reads `config/importmap.rb` of a Rails app as data:
`pin "name", to: "file.js"` and `pin "name"` (the file `name.js`), and
`pin_all_from "app/javascript/<folder>", under: "<prefix>"`. An import
of a pinned name then finds its file in `app/javascript/`, exact (19c,
step 5 comes after `paths`). A pin to an address (`to: "https://…"`) is a
third-party package. Before release C, each Stimulus import of an
import-map app was the entry `imports of a name that no package.json
declares`.

As built (D474):

- A pin finds a file only when the repository holds that file in
  `app/javascript/` (`pin "application"`, `pin_all_from
  "app/javascript/controllers", under: "controllers"`). A pin to an
  address, or to a file outside `app/javascript/` (a file of
  `vendor/javascript/`), is a package: no line, no entry.
- A pinned package that the catalog knows (21a) gives the fact
  `package` with the version of its comment (`# @2.1.0`) and the file
  `config/importmap.rb`, as a package of a `package.json`.
- The browser code of the Rails app is joined into it (D423); its
  packages are then packages of the Rails app (D479).

## The calls of the JavaScript of a Rails app (D421)

A Rails app is a server (22c, "The server of a website") of the
JavaScript App whose folder is its App folder, so a `fetch("/orders/…")`
of a Stimulus controller gets the dashed `calls` line to the controller
file that owns the route.

As built: the case 3 of the servers (22c) also takes the word `Rails
app`. A path that two controllers own (`GET /history` and `POST
/history`) gets its line when the `fetch` has a literal method (D482). The browser code that the core joins into a Rails app counts as a
website for the calls, as a website of 19a does (D480).

# What stays out of all three releases

- The content of ERB, HAML and Slim templates (`render`, `link_to`,
  `turbo_frame_tag`), helpers that views call, callbacks, validations.
- SQL tables and Active Record queries (D45); `db/schema.rb`.
- A constant through an ancestor, `const_get`, `constantize`,
  `method_missing`, `define_method` (27c, the general entry).
- The encrypted credentials; the own hosts of a Rails app
  (`config.hosts`), so no line from a command line that calls the app.
- Rake tasks as `cli` entry points, Action Cable channels, mailer
  previews, Sorbet and RBS types: later, on request.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D414 | The inflection rules |
| D415 | The routes |
| D416 | The views as pages |
| D417 | The associations |
| D418 | Jobs from declared schedules |
| D419 | Services by address |
| D420 | The import map |
| D421 | The calls of the JavaScript of a Rails app |
| D444 to D451 | Release B, as built |
| D470 to D482 | Release C, as built |
| D14, D33, D206, D313 | The routes; Jobs |

# Related

- [The Ruby reader](/spec/27a-ruby-reader.md), [relations](/spec/27c-ruby-relations.md)
- [The jobs](/spec/21c-jobs.md), [the addresses](/spec/22a-addresses.md)
- [Pages and routes of frameworks](/spec/22c-website-api-pages.md)
- [The JavaScript imports](/spec/19c-js-imports.md)
