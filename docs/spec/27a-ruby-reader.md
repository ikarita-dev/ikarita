---
type: Spec
title: "ikarita spec 27a — the Ruby reader: files, Apps, words, parser and limits"
description: "How the Ruby reader of issue 8 finds its files and its Apps (a gem, a Rails app, a Rails engine, a Rack app, a Ruby program), gives their word, outputs and tags, which files it reads as data (Gemfile, gemspec, config/application.rb, config.ru, config/database.yml), its parser tree-sitter-ruby, its limits, its speed and its entries. The first of five files on the Ruby reader; accepted by the owner on 2026-12-19."
tags: [ikarita, spec, ruby, issue-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-25T19:50:03+09:00" }
verified: { by: "human:adusingi", at: "2026-12-19T12:58:00+09:00" }
---

This file is the first of five files on the Ruby reader (issue 8). It is a
draft: the owner has not accepted it. The proposed rows D400 to D422 are
in `decisions-draft.md` of the session; the open points are in
`open-points.md`.

| File | What it specifies | Release |
| --- | --- | --- |
| `27a` (this file) | The files, the Apps, the word, the outputs, the tags, the parser, the limits, the speed, the entries | A |
| [27b](/spec/27b-ruby-inside.md) | Folders and files, what is left out, the descriptions, the template, the skill | A |
| [27c](/spec/27c-ruby-relations.md) | `require`, `require_relative`, constants by Zeitwerk naming, gems of the repository, services, databases, variables | A |
| [27d](/spec/27d-ruby-examples.md) | The examples, the tests, the order of work, the size and the speed | A |
| [27e](/spec/27e-ruby-rails-later.md) | Routes, views, associations (B); jobs, addresses, the import map (C) | B, C |

**The goal.** A person opens the map of a Rails app or of a gem and
recognises it: the app, its `app/models`, `app/controllers` and
`app/services`, which file uses which, PostgreSQL and Stripe, and what
breaks when a model changes. Today each `.rb` file is only counted in
`Languages that the map cannot read` (D230).

**The release split** (D400). Three small releases:

- **A**: this file, 27b, 27c, 27d. The structure, the descriptions and
  all relations, also constants. A Rails app has almost no `require`
  between its files: without the constant rule, release A gives a Rails
  map with no line between two files (D403).
- **B**: the entry points of Rails (routes, views as pages) and the model
  associations, which share the singular and plural rules of Rails.
- **C**: jobs from `config/recurring.yml` and other schedules, services
  by address, the import map of the JavaScript reader.

# Rules for the whole reader

- The reader identifier is `ruby`. It comes after `js` in the reader
  order.
- It reads only the files of the list of the core (03a). It runs no
  command: no `ruby`, `bundle`, `gem`, `rails` or `rake` (D59). **It never
  runs code of the repository.** A `Gemfile`, a `.gemspec` and
  `config/application.rb` are Ruby code: the reader reads only their
  literal forms below, from the tree of the parser.
- It reads no `Gemfile.lock`, no `.ruby-version`, no
  `config/credentials*.yml.enc`, no `.env` file, no `master.key`.
- **The code files** are the files with the extension `rb`, in
  lowercase, and the executables of a gem (27b), which often have no
  extension (`exe/tidy-csv`). A `.rake` file, a `Rakefile`, a `Gemfile`, a `.gemspec`,
  `config.ru` and an `.erb` file are no code files: they are read as data
  (below) or not at all.
- The core removes `Ruby` from its table of languages that no reader
  reads (`crates/core/src/not_read.rs`, D230).

**Recognising files** (03a): the list has a `Gemfile`, a `*.gemspec`, a
`config.ru`, or a code file `*.rb`, outside a skipped path.

# The files that the reader reads as data

| File | What the reader takes |
| --- | --- |
| `Gemfile` | each `gem "<name>"` call with a literal name, at the top level or in a `group`, `platforms`, `source … do`, `git … do`, `path … do` or `install_if` block; its groups; its `path:` option; the line `gemspec` |
| `*.gemspec` | in the block of `Gem::Specification.new`: `name`, `summary`, `description` (literal strings), `executables`, `bindir` (literal), each `add_dependency` and `add_runtime_dependency` with a literal name |
| `config/application.rb` | the first `class <Name> < Rails::Application` and the module around it; `config.autoload_lib(ignore: [...])` with literal names |
| `config.ru` | the text only, for a description (27b) |
| `config/database.yml` | each line `adapter: <value>` at any depth, by a scan of lines (27c); the file holds ERB, so it is not parsed as YAML |
| `lib/**/engine.rb` of a gem | a `class … < Rails::Engine` (or `< ::Rails::Engine`) |

- A value that is not a literal (`spec.summary = SUMMARY`, `gem name`)
  gives nothing, with no entry.
- **A Gemfile or gemspec that cannot be read** (not UTF-8, too large, or
  a parse with an error before the forms) does not stop the tool (as
  D228): the reader takes what it can read, and the map gets the entry
  `Gemfiles and gemspecs that cannot be read`, with the place.
- `eval_gemfile` and a `gem` call in a loop or a method are not read: the
  entry `gems that the Gemfile declares in code`, at the line.

# The Apps

An App is a unit that runs or is built (D204). Each App has one App
folder; a folder has at most one Ruby App. A code file belongs to the
Ruby App with the deepest App folder that contains it. A `.rb` file is
never part of a crate, a Go module or a JavaScript App.

**One box for a Rails app** (D423; it changes D422 for Rails). All that
is in the folder of a Rails app or a Rails engine is inside its box, also
`app/javascript`. The JavaScript reader still reads those files, but two
of its Apps only build the code of the Rails app:

- a `package.json` whose scripts only build and test, for example
  `esbuild app/javascript/*.*`, `tailwindcss …` or
  `bin/rails tailwindcss:build`, with no `main`, `module`, `browser`,
  `exports` or `bin`, no framework, no `index.html`, no Wrangler file and
  no other package that names it;
- the folder `app/javascript` of a folder with `config/importmap.rb`, with
  no package. It is one folder with the word `browser code`.

From the PHP reader (31a, D556), `vite`, `vp`, `mix` and `encore` count as
build commands here too (example `ruby-rails-vite`).

The reader gives the Rails apps and engines in the list `hosts` of its
facts, and the JavaScript reader gives these two Apps in the list `joins`.
The core puts each App of `joins` into the App of `hosts` of another
reader with the deepest folder at or above its folder. A folder of it
with the folder of a part of the Rails app becomes that part (the folder
`app`). Its other parts move under the part that took their parent. Its
files, its tags, its entry points and its pages go to the Rails app, and
so do its npm packages: `@twilio/voice-sdk` gives the Rails app its line
to Twilio. The folder `app/javascript` has the word `browser code`. The
reader also gives the word of each known folder of Rails (27b) in the
list `folderWords` of its facts; a folder of a joined App that stays
takes that word, so `app/views` with only a service worker is `Rails
views` (D431).

A static website beside the folders of Rails (`cli-site/` with its
own `index.html`) is a website App of its own, not a folder of the Rails
app (19a, D433). A Rails app in the root folder is one row with the
repository in the tree and one step with it in the path row (12d, 20b,
D429).

A `package.json` with a script that starts its own program, for example
`node agent/server.js`, in the folder of the Rails app is a part inside the
Rails app (D440): it keeps its kind word `Node.js program`, its package
name, its description and its own services. The JavaScript reader lists
such an App in `inside` (03a); the core gives it the Rails app as parent
and the role `inside`. In another folder it stays its own App. The
default error pages of Rails (`public/404.html`,
`public/406-unsupported-browser.html`: three digits, then words with `-`)
are no pages of the app (D437). The files of `app/javascript` of importmap are still in the
Rails app. A Go module in `cli/` stays a box beside the Rails app (D234).
Examples: `ruby-rails-esbuild`, `ruby-rails-node-program`,
`ruby-rails-importmap` (27d).

| Field | Value |
| --- | --- |
| kind | `ruby-app` |
| role | `app` |
| stable name | `ruby-app:<App folder>`, for example `ruby-app:.`, `ruby-app:gems/auth` |
| label | the `name` of the gemspec; else the name of the App folder (`web/shop` gives `shop`); `.` for the root folder, as in 19a. The map data never holds the name of the repository (02a, "Sameness"), so the page shows the name of the repository for the label `.` of an App (D426, D427) |
| `facts` | a Rails app: `module`, the module of `config/application.rb` as Ruby writes it (`Shop`), on its card (D426) |
| parent | none |
| `code` | the gemspec; else `config/application.rb`; else `config.ru`; else the `Gemfile`; line null |
| `folder` | the App folder |
| `ownFiles` | `Gemfile`, `Gemfile.lock`, the gemspec, `Rakefile`, `config.ru`, `.ruby-version`, and each file of `config/` |

The reader finds the Apps in this order. Each step sees only the folders
that the steps before did not take.

1. **A gem:** a folder with a `*.gemspec` (the first in byte order when
   there are several). Not in a folder named `template`, `templates`,
   `vendor`, `spec`, `test` or `examples`.
2. **A Rails app:** a folder F with `F/config/application.rb` that holds
   `< Rails::Application`.
3. **A Rack app:** a folder with a `config.ru`.
4. **A Ruby program:** a folder with a `Gemfile` that holds at least one
   kept code file (27b) outside its tests and scripts.

A folder of steps 1 to 4 with no kept code file and no `config.ru` is no
App (as a package with nothing left, 19a). So a `Gemfile` that only
installs tools (a Jekyll site, CocoaPods, fastlane) gives no box.

**A code file of no App** is loose: the entry
`Ruby files outside a Gemfile, a gemspec and a Rack app` for each folder
of the root that holds one, at its first file (D406; open point 3). A
file that 27b leaves out by its folder (a Homebrew formula, a test)
does not count.

# The word, the outputs and the tags

## The word

The first row that is true gives the word (D32, D204). "Names X" means
that the `Gemfile` of the App (any group except `development` and
`test` alone) or its gemspec dependencies has X.

| Sign | Word |
| --- | --- |
| step 2 | `Rails app` |
| a gem whose `lib/` has an `engine.rb` with `< Rails::Engine` | `Rails engine` |
| step 3, and names `sinatra` | `Sinatra app` |
| step 3, and names `hanami` | `Hanami app` |
| step 3 | `Rack app` |
| a gem with `executables`, or with an `exe/` folder that holds a file | `command-line program` |
| a gem | `gem` |
| step 4 | `Ruby program` |

## The outputs

| Output | When |
| --- | --- |
| `website` | `Rails app`, `Sinatra app`, `Hanami app`, `Rack app` |
| `library` | `gem`, `Rails engine` |
| `binary` | `command-line program`, `Ruby program` |

The word `gem` says `library`, so the box has no chip (D242).

## The tags

A tag is the name of a gem of this fixed list, as written, when the App
names it in any group: `rails`, `sinatra`, `hanami`, `roda`, `grape`,
`turbo-rails`, `stimulus-rails`, `view_component`, `phlex-rails`,
`devise`, `omniauth`, `avo`, `activeadmin`, `graphql`, `thor`, `sequel`,
`mongoid`, `mcp`, `fast-mcp` (D439: the rule of the tags of npm). Of the
web frameworks, an App shows only the one of its word: a Rails app shows
`rails`, not `sinatra`. The asset tools, the job libraries and the
database drivers are no tag: the database box shows the engine. A gem of
the repository is never a tag (19a).

# The parser

The reader parses with `tree-sitter` 0.26 (D208) and one more grammar
(D401):

| Crate | Version | Licence | Its need | For |
| --- | --- | --- | --- | --- |
| `tree-sitter-ruby` | 0.23.1 (2024-11-11) | MIT | `tree-sitter-language` 0.1; `cc` 1.1 to build | `.rb`, `Gemfile`, `*.gemspec`, `config.ru` |

Checked on crates.io on 2026-12-19: the newest version; the licence is in
the list of 16d; no `rust-version`; the organisation `tree-sitter` keeps
it. The build worker builds it with Rust 1.89 first, before other work.

**The cost**, estimated: its `parser.c` has 15.3 MB and an external
scanner (heredocs and strings). Compiled alone with `-O2` it has 2.09 MB
of code, against 0.41 MB for the JavaScript grammar, which costs 0.4 MB
in the binary (19a). So the binary grows by about 2.1 MB, from 12.36 MB.
The build worker measures it.

**Not chosen:** `ruby-prism` 2.3.0 (MIT; the parser of Ruby itself) needs
`bindgen` and libclang to build, so each `cargo install` needs a C tool
chain with clang; `lib-ruby-parser` 4.0.6 (MIT, pure Rust) reads only the
syntax of Ruby 3.1 and has no release since 2024.

## A file with an error

As D229: the file stays a part; the reader gives the facts of the nodes
before the first error (declarations, `require` lines, references); the
description when it is before the error; and the entry
`Ruby files that the map reads only in part`. tree-sitter-ruby refuses
some valid code (a rare heredoc form, new syntax); an error does not prove
that the file is wrong.

**Two valid forms that the grammar refuses** (D893). For a file with an
error, the reader changes the text of these forms and parses it a second time:

| Form | The text of the second parse |
| --- | --- |
| `tag.div id: 1, &` : a block with no name after a comma, with no parentheses | the comma and the `&` are spaces |
| `def index = render json: x` : a method of one line whose body is a call with no parentheses | `def index = render(json: x)` |

Each token keeps its line and its column. A comment and a fixed text do not
change. The second tree counts only when its first error is later or when it
has none. The finder of the comments (29a) uses the same text. A file that
still has an error is in the entry above, with its path.

The measure of 2026-12-25: 22 of 34 013 Ruby files of ten public
repositories had an error, 18 with the first form and 4 with the second one.
With the second parse, none has. The forms `*`, `**` and `...` parse as they
are. No release of the grammar reads the two forms.

# The limits

The limits of 19a apply, with Ruby words:

| Limit | Value | Over the limit |
| --- | --- | --- |
| A code file, a Gemfile, a gemspec | 4 MiB | refused; the entry `files too large or too deeply nested to read` |
| Tokens of a file | 500 000, counted before the parse by a linear scan | refused |
| Time of one file in the parse child | 60 seconds (D163) | refused |
| References and requires of one file | 10 000 | the first count; the entry `Ruby files with references over the limit of the map` |
| `config/database.yml` | 10 000 000 bytes | not read; the entry of a file that cannot be read |
| Kept code files of the repository | 20 000, in byte order | the entry `code files over the limit of the map` |

The reader parses in **the parse child** (03e), and walks the tree with
a cursor, not by recursion. One request holds up to **64 files** and up
to **250 000 bytes** of files together; a larger file is alone in its
request (D490). The kept code files go in their order, so the 1 000
files of the speed test take 20 requests, not 1 000. The bound keeps the
rules of the child: the count of tokens gives at most 2 tokens for each
byte, so one request adds at most 500 000 tokens to the work of a child,
no more than one file at the limit of tokens; the child still ends after
the reply in which its work reaches 1 000 000 tokens, and it parses one
file at a time. The time limit is 60 seconds for each file in the
request. When a request of many files stops its child, the reader sends
each of its files again alone: a file that stops a child alone is a file
that a limit refuses, and the other files give the same facts (D163).
The facts and the map are the same as with one file in each request. A file that is not
UTF-8 gives no fact. A path with more `..` than folders has no result.

# The speed

The goal (D318, D387): 1 000 code files of 5 KB in at most 1 second for
the whole command `ikarita map`, on the computer of the measures of 19a.
The work is linear: one parse of each file gives its declarations, its
references and its requires; the index of constants is a table; each
reference is one lookup for each level of its nesting (27c). The four
real Rails apps of the research have 94 to 289 kept files.

# The entries of what the map did not look for

Each entry has the place of the file, and the line when one applies. The
entries of relations are in 27c.

| Text | One entry for |
| --- | --- |
| `Ruby files outside a Gemfile, a gemspec and a Rack app` | each folder of the root with loose files: the first file |
| `Ruby files that the map reads only in part` | each file |
| `Ruby files with references over the limit of the map` | each file |
| `Gemfiles and gemspecs that cannot be read` | each file |
| `gems that the Gemfile declares in code` | each such line |

# Sameness

The same tree gives the same facts (D69, D72). The reader reads the files
in byte order. No fact depends on installed gems, on `Gemfile.lock`, on
the Ruby version or on the case rule of the file system.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D400 | The release split |
| D401 | The parser |
| D402 | The Apps; The word, the outputs and the tags |
| D423 | The Apps (one box for a Rails app) |
| D426, D427 | The Apps (the label and the module) |
| D429, D431, D433 | The Apps (one box for a Rails app) |
| D406 | The Apps (loose files) |
| D59, D204, D228, D229, D230 | Rules for the whole reader; The Apps; A file with an error |

# Related

- [The parts inside an App](/spec/27b-ruby-inside.md)
- [The relations](/spec/27c-ruby-relations.md)
- [The examples and tests](/spec/27d-ruby-examples.md)
- [Rails entry points, jobs and addresses](/spec/27e-ruby-rails-later.md)
- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
- [The libraries](/spec/16d-libraries.md)
