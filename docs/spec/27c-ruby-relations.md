---
type: Spec
title: "ikarita spec 27c — the Ruby reader: relations, gems, services, databases and variables"
description: "Which relations the Ruby reader gives: require_relative and require to a file of the repository (exact), a constant name that the naming rule of Zeitwerk and the class and module declarations resolve to a file (approximate), the gems of the repository (exact); and its facts for the catalog join: the gems of a Gemfile and a gemspec, the constants and requires that use them, the database engine of config/database.yml, the names of environment variables, the new ecosystem rubygems and its first catalog rows. The third of five files on the Ruby reader."
tags: [ikarita, spec, ruby, issue-8]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-19T18:26:04+09:00" }
verified: { by: "human:adusingi", at: "2026-12-19T12:58:00+09:00" }
---

This file is the third of five files on the Ruby reader (release A).
[27a](/spec/27a-ruby-reader.md) gives the Apps and
[27b](/spec/27b-ruby-inside.md) the kept files.

# The facts

| Fact | From → to | Exact | Place |
| --- | --- | --- | --- |
| `import` (D217) | file → file, by `require_relative`, `require`, `autoload` | yes | the line of the call |
| `constant` (new in 02b) | file → file, by a constant name | **no**: dashed (D403) | the line of the first such reference |
| `package-dependency` (D217) | App → App, by the Gemfile or the gemspec | yes | the line of the `gem` or `add_dependency` call |

For one `from`, `to`, fact and file, the reader gives the fact with the
lowest line. A file never relates to itself (D132). Cycles are normal.

# require_relative, require and autoload

| Form | Path that it tries |
| --- | --- |
| `require_relative "x"` | `x` from the folder of the file, then `x.rb` |
| `require "x"` | `x.rb` in each **load folder** of the App, in this order: its `lib/`; the `lib/` of each gem of the repository that it names (below); for a `Ruby program`, `Rack app` and `Sinatra app` also the App folder |
| `autoload :Name, "x"` | as `require "x"` |
| `load "x.rb"` | as `require_relative` from the App folder |

- The argument must be a fixed text: a string, or a `__dir__` / `File`
  join of strings is not read. Another argument gives the entry
  `requires whose path is not a fixed text`, at the first such call of
  each file.
- A found kept file gives the relation. A found left-out file comes back
  (27b) unless it is a test; a test gives nothing.
- `require_relative` that finds no file: the entry `requires of a file
  that the repository does not hold`. A `require` that finds no file is a
  gem or the standard library: no relation, no entry (a Gemfile does not
  list the gems that other gems bring, so an entry would be false).
- A require in a test file or in a file that 27b leaves out gives
  nothing.

In the real Rails apps of the research, not one `require` of `app/` or
`lib/` names a file of the app: they name `json`, `net/http`, `digest`
or a gem. The relations of a Rails app come from its constants.

# Constants by the naming rule of Zeitwerk

Rails loads a constant from the file that its name gives: `Billing::Refund`
is `billing/refund.rb` in an autoload folder. The reader uses this rule,
and the declarations of the code, to find the file of a constant name
(D403, D407).

## The name of a path

The **roots** of an App are its kept folders of 27b: for a Rails app or
engine each `app/<x>/`, each `app/<x>/concerns/`, and `lib/`; for a gem
`lib/`; for the other words the App folder and `lib/`. The name of a
kept file is its path from the deepest root that contains it, without
`.rb`, with each `/` as `::`: `app/services/billing/refund.rb` gives
`billing::refund`. Each folder below a root gives a namespace name
(`billing`).

**A segment matches a name of a file or folder** when both are equal
after the removal of each `_` and a change to lowercase (ASCII). So
`HTTPClient`, `HttpClient` and `http_client.rb` match. Reason: Rails
writes `http_client.rb` for `HttpClient`, and for `HTTPClient` when the
app declares the acronym `HTTP` in code that the reader does not run
(`config/initializers/inflections.rb`). When two names of one folder
match one segment (`foo_bar.rb` and `foobar.rb`), the name that is equal
to the segment in snake case wins; else neither.

## The index

The index of an App holds each **known name**:

1. the name of each kept file and each namespace folder (above);
2. the full name of each `class` and `module` of each kept file: the
   names of the declarations around it joined with `::`, as Ruby writes
   them (`module Billing` / `class Refund` gives `Billing::Refund`;
   `class Billing::Refund` gives the same).

The index also holds the names of each gem of the repository that the
App names (below), so that a host app reaches its engine.

**The owner** of a known name is the file whose path names it; else,
when exactly one kept file declares it, that file; else none (a
namespace module that many files open, with no file of its own).

## The references

The reader takes, in the code of each kept file, outside comments and
strings: each constant (`Order`), each scoped constant
(`Billing::Refund`, `::Order`), the superclass of a `class`, and the
constants of `include`, `extend` and `prepend`. A constant in a string
(`class_name: "Order"`, `"Order".constantize`) and a symbol
(`has_many :orders`) are not references in release A (27e).

## The resolution

For a reference `s1::…::sn` in a file F, the **nesting** is the list of
the full names of the `class` and `module` statements around it,
innermost first; a compact statement (`class Billing::Refund`) adds only
its full name, as in Ruby.

1. `::s1…` (a leading `::`): the only candidate is `s1` at the top.
2. Else the candidates of `s1` are `n::s1` for each n of the nesting,
   innermost first, then `s1` at the top. The first candidate that is a
   known name is the meaning of `s1`; Ruby stops at the first scope that
   has it. When none is known, the reference gives nothing (Ruby, a gem
   or a constant of a superclass).
3. The meaning of the whole reference is that name followed by
   `s2…sn`. Take its longest start that is a known name with an owner:
   `Billing::Refund::Error` gives the owner of `Billing::Refund`.
4. When the owner is F, nothing. Else the relation F → owner, fact
   `constant`, with `found.name` = the reference as written.

5. **No line to a base class of the app** (D424). When the reference is
   the superclass of a `class` statement of F and its last name is
   `Application` followed by a capital letter (`ApplicationRecord`,
   `ApplicationController`, `ApplicationJob`, `ApplicationMailer`, also
   `Accounts::ApplicationController` of an engine), or it is
   `ApplicationCable::Connection` or `ApplicationCable::Channel`, step 4
   gives no relation. Almost every model, controller and job has this
   line, so it hides the other lines. The file gets the fact
   `base-class` with the reference as written, and its card says
   `base class ApplicationRecord`. Each other constant line stays, also a
   superclass that is not a base class of the app.

The relation word on the card stays `constant <Name>` (D428).

Example (made up), in `app/services/billing/refund.rb`:
`module Billing` / `class Refund` / `def call; Order.find(id); Receipt.new; end`.
`Order` is not `Billing::Refund::Order` nor `Billing::Order`, so it is
`Order`, owned by `app/models/order.rb`. `Receipt` is
`Billing::Receipt` when `app/services/billing/receipt.rb` exists, else
`Receipt` at the top.

**Not followed:** the ancestors of a class (Ruby also looks in the
superclass and the included modules), `const_get`, `constantize`, a
constant that a method defines. The map says so once, with the general
entry `constants that Ruby finds through an ancestor or by a name in a
string` (place null), for each repository with a Ruby App.

**Why approximate** (D403, D48): the reader resolves by the text only,
as the `path` fact of Rust (04c). A class can be opened in two files, and
an ancestor can hide a name. In the research, 800 of 820 files declare
the name of their path, and no class is declared in two files; the lines
are right, but not proved.

# The gems of the repository

A `package-dependency` from App A to App B (exact) when:

- the Gemfile of A has `gem "<name>", path: "<p>"` and `<p>` from the
  folder of the Gemfile is the App folder of B; or
- the Gemfile of A (outside `development` and `test` alone) or the
  gemspec of A (`add_dependency`, `add_runtime_dependency`) names the
  `name` of the gemspec of exactly one App B.

`gemspec` in a Gemfile names the gem of the same folder: no relation.
The fact counts in the graph of the join (07e, D217).

# Gems as services and databases

The Ruby reader gives `PackageFact`s (21a) with the new ecosystem
`rubygems` (D408). It asks the catalog of `ikarita-model`.

| Kind | From | Fact |
| --- | --- | --- |
| Declared (`declared: true`) | the App | each `gem` of the Gemfile in a group other than only `development` and `test` (a gem with no group counts), and each `add_dependency` / `add_runtime_dependency` of the gemspec; `version` = the first requirement string as written (`~> 13.0`), else null; `manifest` = the Gemfile or gemspec; `place` = the line of the call |
| Used (`declared: false`) | the deepest code part: the file | a constant reference whose start is the `lib` of a `rubygems` row (`Stripe`, `Aws::S3`, `Twilio`), when the App declares that gem in any group and the reference names no class or module of the App below that constant (`Twilio::Resolver` is the App's code when it opens `module Twilio`; `Twilio::REST::Client` stays the gem); or a `require` of the gem name, or of a path that starts with it and `/` |

- **The column `lib`** of `packages.txt` (21b) holds, for `rubygems`, the
  constant of the gem: a gem is called by its constant, and Bundler
  requires each gem, so a `require` line is rare. The test of 21b checks
  that a `rubygems` row has a `lib`.
- **The engine of Active Record** (D409): the row `rubygems |
  activerecord | <adapter> | ActiveRecord::Base | <engine>`. A file that
  names `ActiveRecord::Base` (in a Rails app, `ApplicationRecord`) gives a
  used fact of `activerecord` with `variants` = each distinct value of
  `adapter:` in `config/database.yml` of its App, and `schema` = that
  file (as the Prisma provider, 21a). With no such value, `variants` is
  empty and the row with the target `-` gives the entry `database
  packages that do not name their engine`. So the line goes from
  `application_record.rb` to PostgreSQL, and each model reaches it
  through `ApplicationRecord`.
- The scan of `config/database.yml` takes each line whose text, after
  spaces, is `adapter:` and a plain word; a value with `<%` is not read.
- A gem whose row has the target `-` (`sequel`, `activerecord` with no
  adapter) gives the entry `database packages that do not name their
  engine` at the place of its fact, as in 21a.

## The first rows (D410)

Each name is the exact name on rubygems.org, checked on 2026-12-19.

| Target (21b) | Gem → `lib` |
| --- | --- |
| `stripe` | `stripe` → `Stripe` |
| `resend` | `resend` → `Resend` |
| `postmark` | `postmark` → `Postmark` |
| `sendgrid` | `sendgrid-ruby` → `SendGrid` |
| `mailgun` | `mailgun-ruby` → `Mailgun` |
| `amazon-ses` | `aws-sdk-ses` → `Aws::SES`; `aws-sdk-sesv2` → `Aws::SESV2` |
| `s3` | `aws-sdk-s3` → `Aws::S3` |
| `amazon-sqs` | `aws-sdk-sqs` → `Aws::SQS` |
| `twilio` | `twilio-ruby` → `Twilio` |
| `vonage` | `vonage` → `Vonage` |
| `openai` | `openai` → `OpenAI`; `ruby-openai` → `OpenAI` |
| `anthropic` | `anthropic` → `Anthropic` |
| `sentry` | `sentry-ruby`, `sentry-rails` → `Sentry` |
| `bugsnag`, `rollbar` | `bugsnag` → `Bugsnag`; `rollbar` → `Rollbar` |
| `posthog`, `mixpanel` | `posthog-ruby` → `PostHog`; `mixpanel-ruby` → `Mixpanel` |
| `algolia`, `meilisearch`, `typesense`, `elasticsearch` | `algolia` → `Algolia`; `meilisearch` → `Meilisearch`; `typesense` → `Typesense`; `elasticsearch` → `Elasticsearch` |
| `cloudinary` | `cloudinary` → `Cloudinary` |
| `google-cloud-storage` | `google-cloud-storage` → `Google::Cloud::Storage` |
| `azure-blob-storage` | `azure-storage-blob` → `Azure::Storage::Blob` |
| `pusher`, `ably` | `pusher` → `Pusher`; `ably` → `Ably` |
| `rabbitmq`, `kafka` | `bunny` → `Bunny`; `ruby-kafka` → `Kafka`; `rdkafka` → `Rdkafka` |
| `postgresql` | `pg` → `PG`; `activerecord` with `postgresql`, `postgis` |
| `mysql` | `mysql2` → `Mysql2`; `trilogy` → `Trilogy`; `activerecord` with `mysql2`, `trilogy` |
| `sqlite` | `sqlite3` → `SQLite3`; `activerecord` with `sqlite3` |
| `sql-server` | `activerecord` with `sqlserver` |
| `mongodb` | `mongo` → `Mongo`; `mongoid` → `Mongoid` |
| `redis` | `redis` → `Redis`; `sidekiq` → `Sidekiq` (open point 6) |
| `google-sign-in`, `x-sign-in`, `facebook-sign-in` (new, D434) | `omniauth-google-oauth2` → `OmniAuth::Strategies::GoogleOauth2`; `omniauth-twitter` → `OmniAuth::Strategies::Twitter`; `omniauth-twitter2` → `OmniAuth::Strategies::Twitter2`; `omniauth-facebook` → `OmniAuth::Strategies::Facebook` |
| `-` | `activerecord` with no adapter; `sequel` → `Sequel` |

No row: `omniauth` itself, `solid_queue`, `solid_cache`,
`solid_cable` (they use the database of the app), `httparty`, `faraday`
(general clients), `devise` (sign-in that the app runs itself, 21b).

# Variables

A `VariableFact` (21a) for each fixed name in `ENV["NAME"]`,
`ENV.fetch("NAME")` (with or without a default or a block),
`ENV.key?("NAME")` and `ENV.include?("NAME")`. `from` is the file; a read
in a Ruby file of `config/` (an initializer, an environment) gives a fact
from the App, because Rails code reads most keys there (D411). Another
argument gives the entry `environment variables with a name that is not a
fixed text`. The encrypted credentials are never read; `credentials.dig`
gives no fact in release A (open point 7).

# Local addresses

A string `http://127.0.0.1:<port>` or `http://localhost:<port>` (with
any path after the port) in a Ruby file of an App is a `LocalCallFact`
(03a) with its port, the address, and the variable of the
`ENV.fetch("NAME", default)` whose default is the string or the constant
that holds it (`ENDPOINT = "http://127.0.0.1:4100".freeze`). The
JavaScript reader gives a `ListenFact` for each port of a start script of
a `package.json`: a script named `start`, `dev` or `serve`, or a name that
ends with `:start`, `:dev` or `:serve`, with `--port N`, `--port=N`,
`-p N` or `PORT=N`. The core draws an approximate line from the file to
the one program on the port, with the fact `address` and the name
`PLANNER_URL, default http://127.0.0.1:4100`. With no program, or with two
programs on the port, there is no line (D441). Example:
`ruby-rails-node-program`.

The box of a service or a database shows one package, with no version
(`package stripe in Gemfile`), and the box of a data store with no
package only its first fact; the card shows each fact. A
package has one fact for each manifest: the declaration with its version,
and no bare fact of a use beside it (D438). The package line is never
cut: the name stays whole and never breaks at a hyphen, and the box
leaves out ` in <manifest>` when the line does not fit; a data store
leaves out the word of its fact (D442). The box
shows first a package of the reader of the Apps that use the service:
the gem for a Rails app, `package.json` for a JavaScript program (D443).

# What the map did not look for

| Text | Place |
| --- | --- |
| `requires of a file that the repository does not hold` | each call |
| `requires whose path is not a fixed text` | the first such call of each file |
| `constants that Ruby finds through an ancestor or by a name in a string` | the repository (general) |
| `database packages that do not name their engine` | the used fact (21a) |
| `environment variables with a name that is not a fixed text` | the first such read of each file (21a) |

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D403 | Constants by the naming rule of Zeitwerk; Why approximate |
| D424, D428 | The resolution (step 5; the word of the line) |
| D407 | The name of a path (the match of a segment) |
| D408 | Gems as services and databases (`rubygems`, `lib`) |
| D409 | The engine of Active Record |
| D410, D434 | The first rows |
| D411 | Variables |
| D45, D48, D132, D217, D272–D279 | The facts; Gems as services |

# Related

- [The Ruby reader](/spec/27a-ruby-reader.md), [inside an App](/spec/27b-ruby-inside.md)
- [Services and databases](/spec/21a-services-databases.md), [the catalog](/spec/21b-catalog.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The core: the join](/spec/07e-core-join.md)
