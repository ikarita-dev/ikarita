---
type: Spec
title: "ikarita spec 33f — the path of a request in a Ruby on Rails app"
description: "The first picture of a Rails app: the routes, the controllers, the models with their tables, the views beside the code that answers, the files for the browser, the services and the e-mails; the facts of the Ruby reader behind it, what the map does not say, the example ruby-rails-workshop and the comparison with public apps."
tags: [ikarita, spec, reader, ruby, rails, picture]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T11:47:11+09:00" }
---

[33a](/spec/33a-request-map.md) and [33b](/spec/33b-request-map-work.md) say
how the picture of a request works. This file says what is different for
Rails. It is a part of release D of 33b (initiative I9).

# What a person sees

| Station | In a Rails app |
| --- | --- |
| The way in | `config/routes.rb`, with the files of `config/routes/` |
| The answer | `app/controllers/` |
| The data | `app/models/`, with the names of its tables |
| The pages | `app/views/` |
| The files for the browser | the code that the views load (`app/javascript/`, `app/frontend/`), else `app/assets/`, else `public/` |

A person reads the picture from the left to the right:

1. `request` goes to `routes.rb`, which `runs` the controllers.
2. The controllers `asks` the models, which `reads and writes` the database.
3. The controllers `shows` the views, which `loads scripts`.

**The pages are beside the code that answers** (D881). Rails has the
controllers and the views in one folder, `app/`. The frame of that folder has
two columns: the code at the left, the views and the scripts at the right. A
frame has two columns when it holds the code that answers and the pages, in
each language.

**The other folders of `app/` stay in the picture** (D882): the jobs, the
mailers, the services and the helpers are where the data goes. When the
picture is too large, the folders of the views and the rows of the settings
leave first, and the folders of `app/` last. A row that says which file
chooses the database leaves after the other rows.

**The pages of a request come first** (D882). In the folder of the views, the
folders that an action shows stay before the layouts, the shared pieces and
the text of the e-mails. This holds for each framework. When the folder of the
text of the e-mails has no box and no line to a mail service shows, the line
`sends e-mails` goes to the folder of the views: data that leaves the app always
shows.

**A word that the edge of the picture would cut goes to the next free place**
(D976).

**A word is near no other line** (33b). When it can, the word of a line keeps
two steps of the grid from each other line, then one step, then none.

**The words say the data** (D883). The box of the models says
`7 tables: repairs, bikes, customers +4`; the table whose model the most parts
use is first. The box counts the tables of the models in its own folder. The
box of the only SQL database counts all tables of the App: `7 tables`.
CakePHP and Laravel have these words too, and the words of the services below
(D894). When the code names no table, the database keeps `chosen in ...`: the end of the
path that fits in one line, with `…/` before it (the card has the complete path). The
card of the database always names the file that chooses the engine, with its
line: `engine set in config/database.yml:3` (D896).

**A line to a service starts at the code that calls it** (D886). An
initializer that sets the key of Stripe is no call. Its line shows only when a
person selects it, or when no other code has one. The word says what the app
does: `takes payments`, `sends e-mails`, `keeps files`, `signs in`, `calls`.

**Each service, database and store of the app has its box** (D898), in the
picture of each framework:

| What the code says | The picture |
| --- | --- |
| a call | a line from the caller |
| a caller that `+N more` hides | a line from the frame of the caller |
| only settings | a line from the settings |
| only a package | a box with no line: `package in Gemfile`; it is after the others |

When a library of the repository calls this service, and no box of the App
does, the library has the line (D975): `packages/mail` → SMTP `sends
e-mails`. Of several libraries, only the one with the most relations has its
line at rest; the others show theirs when a person selects them. A service that
the App does not name gets no new box.

For Rust and Go, a service with only a package has a line from the folder of the
code, as in 33c. A folder of content is no store outside: it has its box in the
frame.

**Settings that use a gem** (D898). The reader reads only names, and never a key:

- `config.omniauth :google_oauth2` and `provider :google_oauth2` use the gem
  `omniauth-google-oauth2`, when the app declares it and the catalog has it;
- `config.active_storage.service = :amazon` in `config/environments/production.rb`
  (else in `config/application.rb`) chooses a service of `config/storage.yml`. Its
  class `S3`, `GCS` or `AzureStorage` uses the gem of that service, when the app
  declares it. A name that the code calculates, and the services of the other
  environments, give no line.

**The first picture.** When only one App of the repository answers requests
and it is in the root folder, its picture is the first picture, also when the
repository has other Apps (D887). This is the rule of I6 for each framework. A
library, and an engine or another App that this App has as a package, answer only
inside an App: they do not count (D899).

When several Apps answer, the App in the root folder is the first picture when it
answers more than half of the addresses of the repository (D909). An example is a
Rails app, and beside it a command line program in `cli/` with a small local
server. The other App stays in the picture as the box of its folder. The addresses
of a library, or of an App that another App has as a package, do not count. With
half of the addresses or less, and with no App in the root folder, level 1 shows
all the Apps first.

# The facts of the Ruby reader

The core reads the facts of 33b and 33d. Only the table of a model is new.

| Fact | From |
| --- | --- |
| `runs-route` | each route with the controller that answers it, at the line of the route (27e) |
| `shows-page` | `render` with a fixed name in an action; an action with no `render` shows the view with its name; an action that the class does not write, but whose view is there, shows it too. The folders of the views of the base classes count, as in Rails |
| `includes-template` | a partial, a collection, a layout: the one of the class, of its base class, or `layouts/application` |
| `sends-mail` | a method of a mailer and its view |
| `loads-script` | the tags of a view: `javascript_importmap_tags`, `javascript_include_tag`, `vite_javascript_tag`, `stylesheet_link_tag`, `src` and `href` of a file in `public/`; `data-controller` for a Stimulus controller |
| `model_tables` | the file of a model and its table, below |

One folder is one part. A folder with settings and with kept code (`config/`)
has the kind of the settings.

## The tables

A class below `ActiveRecord::Base` has a table when one of these proves it
(D884):

1. `self.table_name =` with a fixed text or a symbol.
2. A schema has the table with the name that Rails gives: `Bike` has `bikes`.
   A schema is `db/*schema.rb` or `db/*structure.sql`. The inflection rules of
   the app count (27e). `Admin::User` has `users` or `admin_users`; when the
   schema has the two, the map says nothing.
3. A class below another model with a table has the table of that model.

Without a proof the reader gives no table: an abstract class, a view of the
database, a model of a gem.

The table of a model is a fact of its own (D894). It does not say that a
request uses the table: the facts of 35a say that, for each method.

**CakePHP and Laravel** (D894). The table of a model comes from `$table` or
`setTable()`, also of a class above it, or from the name that the framework
gives to the class. A class that other models extend proves no table by its
name: a base class `Model` of the app has no table `models`. Its table counts
when the code writes the name, or when another file uses the table. An
abstract class with no written name has none.

## The e-mails

A class below `ActionMailer::Base` gives a line from the mailers to the service of
the e-mails (D885). The reader reads only names, never a value:

1. `delivery_method` with a symbol in `config/environments/production.rb`,
   `config/application.rb` or `config/initializers/`, in this order. A known
   service gives its own box (Postmark, SendGrid, Mailgun, Amazon SES, Mailjet,
   Resend). `:smtp` gives the box `E-MAIL SERVER`, `SMTP`,
   `host in the settings` of D846.
2. Else `smtp_settings` in one of these files gives the same box.
3. Else nothing. The settings of the other environments do not count, so
   `:test`, `:file` and `letter_opener` give no box.

A gem of a mail service in the Gemfile gives its box too, as before (27c).
The catalog has the names (21b).

# Other shapes of a Rails app

| Shape | The picture |
| --- | --- |
| Only an API, with no views | The way in, the controllers, the models. No pages and no browser |
| JSON with `jbuilder` | The views are pages: they are what comes back |
| An engine with its own routes | The same picture, in the App of the engine |
| Routes that no controller of the App answers | No request picture; the picture of 08a stays |
| Two Rails apps in one repository | Level 1 with the two Apps; each App has its picture |
| A Rails app in a folder | The page opens it, when it is the only App |
| A Node.js program in the folder of the Rails app (D440) | The program has its own frame; the settings of Rails stay in `config/` |

# What the map does not say

- The way of one address (I4). The addresses to check are in
  [33h](/spec/33h-request-map-rails-addresses.md).
- Which action reads or writes a table: a line goes to the models.
- A table that the code names only when it runs, and a `render` whose name is
  not a fixed text.
- The scripts that a helper of the app loads.
- The delivery of the e-mails when the code chooses it at run time, or when no
  setting names it: Rails then uses a server on the same computer.
- Django, Symfony, FastAPI and Flask have no such picture yet. The general entry
  of D782 says it (D889). Next.js has its own file, [33g](/spec/33g-request-map-nextjs.md).

The names of the tables on the box of the models show for Rails, CakePHP and
Laravel. The core does it for each reader that gives the tables of models.

# The example

`testdata/examples/ruby-rails-workshop` is a small bike workshop in Rails 8
(D888): 6 controllers with 27 URLs, 7 tables, 32 views with partials and two
layouts, a service object that takes a payment with Stripe Checkout, two
mailers, a job at 9 in the morning, two Stimulus controllers with an import
map, and PostgreSQL. Its picture has 85 % at 1440 × 900. Each part has a
description: the files in their comments, the folders, the database, the
services and the job in `docs/ikarita/descriptions/`.

Its questions with one right answer are in `tests/browser/specs/find.spec.js`,
as "The tests" of 33b asks.

# The comparison with public apps

**CakePHP and Laravel**, on 2026-12-25, read only. passbolt (CakePHP): 14
tables in `src/Model/` and 54 in the App with its plugins, the same as a count
by hand; `calls` GitHub and `signs in` with Google are requests in the code.
BookStack (Laravel): 7 tables in `app/Entities/Models/` and 31 in the App, the
same as a count by hand. The comparison found the false table `models` of a
base class; it is repaired.

**Rails.**

The map of five public apps, read only, on 2026-12-25. For each one, some
addresses, pages, scripts and tables were compared with the code by hand.

| App | What is special | Size | Tables of the models | URLs and methods |
| --- | --- | --- | --- | --- |
| A forum (lobsters) | A second program, 17 jobs, routes in a `scope` | 74 % | 39 of 55 in the schema files; the others are of Solid Queue and of the cache | 204 |
| A chat (once-campfire) | `Rooms::Open` is a kind of `Room`; 84 files for the browser | 71 % | 15 of 19 | 179 |
| An API with JSON views (rails-realworld-example-app) | `jbuilder` | 92 % | 5 of 7 | 19 |
| A social network (mastodon) | 176 controllers for `/`, a Node.js program in the same folder, two databases | 68 % | 115 of 123 | 780 |
| An engine (mission_control-jobs) | No table of its own, a test app in the repository | 91 % | none | 22 URLs |

The faults that the comparison found are repaired: a folder that was two
parts, the settings of Rails in the frame of a Node.js program, `0 in
mission_control/` for a folder with only folders, and a line to a service that
started at the settings. Each model with no table has no table in the schema:
it is a view of the database.

# The decisions

D881 to D889, in [the decisions](/decisions.md).
