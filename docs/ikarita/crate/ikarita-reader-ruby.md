---
type: Part
title: "crate ikarita-reader-ruby"
description: "The Ruby reader: the gems, Rails apps and Rack apps of a repository, their folders and files, and the requires and constants between them."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-ruby`

# crate `ikarita-reader-ruby`

- Kind: crate
- Output: library
- Code: [`crates/reader-ruby/src/lib.rs`](../../../crates/reader-ruby/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The Ruby reader: the gems, Rails apps and Rack apps of a repository, their folders and files, and the requires and constants between them.

The doc comment:

> The Ruby reader (27a to 27e; D400 to D417).
>
> It finds the Apps of a repository (gems, Rails apps and engines, Rack
> apps and Ruby programs) from `Gemfile`, `.gemspec`,
> `config/application.rb` and `config.ru`, parses each code file with
> tree-sitter in the parse child, and gives the Apps, their folders and
> their kept files with the relations between them: `require` lines
> (exact) and constant names by the naming rule of Rails (dashed). The
> routes of a Rails app are entry points of its controller files, its
> views are their pages, and the associations of its models are
> constant lines (27e, release B). The path of a request is in `request`
> (33f). It runs no code of the repository, installs nothing and uses no network.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](ikarita-jsonc.md) · exact · Cargo dependency, and 8 relations of parts inside · [`crates/reader-ruby/Cargo.toml:11`](../../../crates/reader-ruby/Cargo.toml#L11)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 48 relations of parts inside · [`crates/reader-ruby/Cargo.toml:12`](../../../crates/reader-ruby/Cargo.toml#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:84`](../../../Cargo.toml#L84)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_jsonc("crate ikarita-jsonc · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::this
  crate__ikarita --> crate__ikarita_reader_ruby
  crate__ikarita_reader_ruby --> crate__ikarita_jsonc
  crate__ikarita_reader_ruby --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 30 parts inside, 2 related parts outside and 171 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::comments`](ikarita-reader-ruby/comments.md) · The comments of a Ruby file (29a, D595), from the tree of its parse. · uses 2, used by 0
- [module `ikarita-reader-ruby::facts`](ikarita-reader-ruby/facts.md) · The facts of a run (27a to 27c): the parts, the relations of the `require` lines, of the constants and of the gems of the repository, the files that are not owned, and what the map did not look for. · uses 19, used by 0

### Row 2

- [module `ikarita-reader-ruby::entry_points`](ikarita-reader-ruby/entry_points.md) · The routes and the views of each Rails app and engine on their parts (27e, "The routes", "The views as pages"; D415, D416). · uses 14, used by 1

### Row 3

- [module `ikarita-reader-ruby::apps`](ikarita-reader-ruby/apps.md) · The Apps of a repository (27a, "The Apps"; D402): a gem, a Rails app, a Rack app and a Ruby program, found in this order; each step sees only the folders that the steps before did not take. · uses 4, used by 8
- [module `ikarita-reader-ruby::inflections`](ikarita-reader-ruby/inflections.md) · The calls of `config/initializers/inflections.rb` as data (27e, "The inflection rules"): `inflect.irregular "a", "b"`, `inflect.uncountable "a"` and `inflect.acronym "A"` with literal words. · uses 9, used by 1
- [module `ikarita-reader-ruby::jobs`](ikarita-reader-ruby/jobs.md) · The jobs of the declared schedules (27e, "Jobs from declared schedules"; D206, D418): the tasks of `config/recurring.yml` of Solid Queue, the keys of the schedule of sidekiq-cron and sidekiq-scheduler, and the `every` blocks of `config/schedule.rb` of whenever. · uses 11, used by 1
- [module `ikarita-reader-ruby::request`](ikarita-reader-ruby/request.md) · The path of a request in a Rails app and in a Rails engine (33f): the way in, the controllers, the models, the views and the files for the browser, with the lines between them. · uses 12, used by 2
- [module `ikarita-reader-ruby::tables`](ikarita-reader-ruby/tables.md) · The table of each model of a Rails app (33f). · uses 9, used by 1

### Row 4

- [module `ikarita-reader-ruby::child`](ikarita-reader-ruby/child.md) · The parse of the reader in its parse child (27a, "The limits"; 03e; D163, D490). · uses 5, used by 15
- [module `ikarita-reader-ruby::services`](ikarita-reader-ruby/services.md) · The gems of the catalog as services and databases, Active Record and the environment variables (27c, "Gems as services and databases", "Variables"; D408 to D411). · uses 10, used by 2

### Row 5

- [module `ikarita-reader-ruby::entries`](ikarita-reader-ruby/entries.md) · What the Ruby reader did not look for (27a, "The entries of what the map did not look for"; 27c; D46): the texts and their entries. · uses 6, used by 6
- [module `ikarita-reader-ruby::run`](ikarita-reader-ruby/run.md) · One run of the reader before its facts: the Apps, their words, the plan of each code file, the parse of the kept files and the files that a `require` brings back (27b). · uses 8, used by 10

### Row 6

- [module `ikarita-reader-ruby::folders`](ikarita-reader-ruby/folders.md) · The folders of a Ruby App that are not code (28a): the static folder `public` of a Rails app, and the paths that the kept files read. · uses 8, used by 2
- [module `ikarita-reader-ruby::keep`](ikarita-reader-ruby/keep.md) · What the reader keeps and what it leaves out (27b, "What the reader keeps", "What is left out"; D404, D406): the folders that Rails or the gem loads, and the reason of each left-out file for the quiet line. · uses 5, used by 5

### Row 7

- [module `ikarita-reader-ruby::associations`](ikarita-reader-ruby/associations.md) · The associations of the models (27e, "The associations"; D417): in a kept file of `app/models/`, each `belongs_to`, `has_one`, `has_many` and `has_and_belongs_to_many` with a symbol names a constant: `class_name:` when it is a fixed text, else the singular of the symbol for `has_many` and `has_and_belongs_to_many`, else the symbol, in camel case. · uses 4, used by 2
- [module `ikarita-reader-ruby::describe`](ikarita-reader-ruby/describe.md) · Where the description of each part comes from (27b, "Descriptions"; D405): a file from the doc comment of its own declaration, else of its first top-level declaration, else from its first comment; a folder from its namespace file; an App from its gemspec, its `config/application.rb`, its `config.ru` or its entry file. · uses 6, used by 1
- [module `ikarita-reader-ruby::parts`](ikarita-reader-ruby/parts.md) · The parts of the reader (27a, "The Apps"; 27b, "Folders and files", "Descriptions"): each App, its folders between the App folder and a kept code file, and each kept code file. · uses 10, used by 5
- [module `ikarita-reader-ruby::require`](ikarita-reader-ruby/require.md) · The file of a `require` line (27c, "require_relative, require and autoload"): `require_relative` from the folder of the file, `require` from the load folders of the App, `load` from the App folder. · uses 4, used by 1

### Row 8

- [module `ikarita-reader-ruby::deps`](ikarita-reader-ruby/deps.md) · The gems of the repository (27c, "The gems of the repository"): an exact `package-dependency` from an App to the App of a gem that its Gemfile names by `path:` or by name, or that its gemspec names. · uses 2, used by 1
- [module `ikarita-reader-ruby::index`](ikarita-reader-ruby/~69ndex.md) · The constants of an App (27c, "Constants by the naming rule of Zeitwerk"; D403, D407): the name of each kept file from its root, the full name of each `class` and `module`, the owner of a known name, and the file of a reference by the lexical nesting of Ruby. · uses 1, used by 8
- [module `ikarita-reader-ruby::mail`](ikarita-reader-ruby/mail.md) · Finds the classes of a Rails app that send e-mails, and the mail service that the settings of production name. · uses 4, used by 1
- [module `ikarita-reader-ruby::named`](ikarita-reader-ruby/named.md) · Finds the services that only the settings of a Rails app name: the ways to sign in with OmniAuth, and where production keeps its files. · uses 4, used by 1
- [module `ikarita-reader-ruby::routes`](ikarita-reader-ruby/routes.md) · The routes of a Rails app or engine (27e, "The routes"; D415): the calls of `config/routes.rb` and of each `config/routes/<name>.rb` that a `draw :name` names, as data, with the scopes of Rails around them. · uses 4, used by 3
- [module `ikarita-reader-ruby::views`](ikarita-reader-ruby/views.md) · The views of a Rails app as pages (27e, "The views as pages"; D416): each template `app/views/<folder>/<name>.<handler>` whose folder names a kept controller or mailer file is a page of that file. · uses 2, used by 1

### Row 9

- [module `ikarita-reader-ruby::word`](ikarita-reader-ruby/word.md) · The word, the outputs and the tags of an App (27a, "The word, the outputs and the tags"; D32, D204, D242). · uses 4, used by 13

### Row 10

- [module `ikarita-reader-ruby::kinds`](ikarita-reader-ruby/kinds.md) · The kinds of the parts of the Ruby reader (27a, 27b; D204, D402): an App, its folders and its code files; and the jobs of the declared schedules (27e, D418). · uses 1, used by 6
- [module `ikarita-reader-ruby::parse`](ikarita-reader-ruby/parse.md) · The parse of one code file with tree-sitter (27a, "The parser"; 27b, "Descriptions"; 27c, "The references"): its `class` and `module` declarations with their doc comments, its constant references with their nesting, its `require` lines, and its file comment. · uses 1, used by 16
- [module `ikarita-reader-ruby::paths`](ikarita-reader-ruby/paths.md) · The paths of the repository (27a, "Rules for the whole reader"), and the code files of Ruby. · uses 1, used by 22
- [module `ikarita-reader-ruby::rails`](ikarita-reader-ruby/rails.md) · The words of the known folders of Rails (27b, D425) and the base classes of a Rails app that get no line (27c, D424). · uses 1, used by 2
- [module `ikarita-reader-ruby::stack`](ikarita-reader-ruby/stack.md) · The size of the stack on which the reader parses (19a, 27a): tree-sitter parses with a stack of its own, and the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries. · uses 0, used by 1
