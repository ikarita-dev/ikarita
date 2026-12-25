---
type: Spec
title: "ikarita spec 27b — the Ruby reader: the parts inside an App and their descriptions"
description: "How the Ruby reader makes the folder and file parts of a gem, a Rails app, a Rails engine, a Rack app and a Ruby program, what it keeps (the autoload folders of Rails, lib, the executables) and what it leaves out (tests, migrations, configuration, scripts, generator templates, Homebrew formulas), where a description comes from (the # comment directly above the class or module that the file is named after; the summary of a gemspec), and the Ruby rule of the description templates, the hook, CI, AGENTS.md and the skill. The second of five files on the Ruby reader."
tags: [ikarita, spec, ruby, issue-8]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-23T23:53:30+09:00" }
verified: { by: "human:adusingi", at: "2026-12-19T12:58:00+09:00" }
---

This file is the second of five files on the Ruby reader (release A).
[27a](/spec/27a-ruby-reader.md) gives the words "App", "App folder" and
"code file".

# Folders and files

Each code file that the reader keeps is a part. Each folder between the
App folder and a kept file is a part (D205, D222).

| Field | Folder | File |
| --- | --- | --- |
| kind | `ruby-folder` | `ruby-file` |
| role | `inside` | `inside` |
| word | `folder`, or the word of a known folder of Rails (below) | `Ruby file` |
| stable name | `ruby-folder:<path>` | `ruby-file:<path>` |
| label | the name of the folder | the name of the file, with `.rb` |
| parent | the folder that contains it, else the App | the same |
| `code` | its first kept file in byte order, at any depth; line null | the file, line null |
| `folder` | the path | null |
| `ownFiles` | none | the file |

Example: `app/models/order.rb` of the Rails app `shop` in the root folder
gives `ruby-folder:app`, `ruby-folder:app/models` and
`ruby-file:app/models/order.rb`. The page goes through `app/`, which
holds only folders, with one click (D243).

- **The true folders** (D222): the reader joins no folder with another
  and no file with its folder. A namespace file beside its folder
  (`app/services/billing.rb` and `app/services/billing/`) stays a box of
  its own; it gives the description of the folder (below).
- A folder with no kept code file in it, at any depth, is no part.
- Files that are not code (`.erb` views, `.yml`, `.rake`, pictures) are
  files of the deepest folder part that contains them (02b). They are no
  boxes. Views become pages in release B (27e).
- A folder of a nested App (a gem in `gems/auth`) belongs to that App.

**The known folders of Rails** (D425). In a Rails app and a Rails engine,
these folders have a word of their own in place of `folder`, from the App
folder. The word says the kind of the folder, never what it does: the
reader makes no description from a name (D52).

| Folder | Word |
| --- | --- |
| `app/models` | `Rails models` |
| `app/controllers` | `Rails controllers` |
| `app/views` | `Rails views` |
| `app/helpers` | `view helpers` |
| `app/jobs` | `Rails jobs` |
| `app/mailers` | `Rails mailers` |
| `app/channels` | `Rails channels` |
| `app/components` | `view components` |
| `app/models/concerns`, `app/controllers/concerns` | `Rails concerns` |

The folder `app/javascript` is a folder of the JavaScript reader with the
word `browser code` (27a, D423). The other folders keep `folder`. A known
folder has its word whatever reader gives it: the reader gives the words
in `folderWords` of its facts, and a folder of a joined App takes them
(D431).

# What the reader keeps

**The kept folders** depend on the word of the App (D404):

| App | Kept |
| --- | --- |
| `Rails app`, `Rails engine` | each folder `app/<x>/` except `app/assets`, `app/javascript` and `app/views`; `lib/`, except `lib/tasks`, `lib/assets`, `lib/generators` and each name of `config.autoload_lib(ignore: …)`; for an engine also the `lib/` of the gem |
| `gem`, `command-line program` | `lib/`; the executables: each file of `exe/`, and each name of `executables` in the folder `bindir` |
| `Rack app`, `Sinatra app`, `Hanami app`, `Ruby program` | each code file of the App folder that the next section does not leave out |

These are the folders that Rails loads by itself (the autoload paths of
Zeitwerk) and the folders that a gem ships. A Rails developer sees the
folders of `app/` as the parts of the app; `app/javascript` belongs to
the JavaScript reader and `app/views` holds templates.

**A file comes back** when a kept file reaches it with `require_relative`
or with a `require` that finds it (27c), also through other such files,
unless it is a test. So a `config.ru` that requires `app.rb` keeps
`app.rb`.

# What is left out

A left-out file is no box and gives no relation. It is in `notOwned`, so
a change of it does not mark a part as changed (D126). The quiet line
counts each reason (D203; 19b "The quiet line").

## By a name of a folder

At any depth below the App folder, compared in lowercase:

| Reason | Folders |
| --- | --- |
| third-party code | the skipped folders of 03a (`vendor`, `node_modules`, a name that starts with `.`) |
| tests | `test`, `tests`, `spec`, `features`, `fixtures`, `factories`, `testdata` |
| examples | `example`, `examples`, `sample`, `samples` |
| scripts | `db/migrate`, `db/seeds`, and `db/` of a Rails app; `bin`, `script`, `scripts`, directly in the App folder, except the executables of a gem; `lib/generators` |
| generated | `templates` and `template` below `lib/generators` or `lib/rails` |
| configuration | `config/` of a Rails app, a Rails engine and a Rack app |
| built | `tmp`, `log`, `public`, `coverage`, `pkg` directly in the App folder; `public` of a Rails app is its static folder, not a built folder (28a, D504) |
| packaging (new) | `Formula`, `HomebrewFormula`, `Casks`, at any depth (D406) |

## By the name or the text of a file

- tests: `<x>_test.rb`, `<x>_spec.rb`, `test_<x>.rb` (in `app/` of a Rails
  app, `test_<x>.rb` is code: D944);
- configuration: `Gemfile`, `Rakefile`, `Guardfile`, `Capfile`,
  `.irbrc`, `<x>.gemspec` are no code files (27a);
- generated: one of the first 5 lines holds `@generated`, `DO NOT EDIT`,
  `Do not edit` or `This file is auto-generated` (so `db/schema.rb`);
- minified: the rule of 19b (more than 5 000 bytes, more than 300 bytes
  for each line).

Ruby gets no one-time helper rule (19b, "One-time helpers"), as Rust and
Go: an initializer in `config/` is configuration, and a file of `lib/`
that only an initializer uses stays on the map.

# Descriptions

| Part | Text of the manifest | Doc comment |
| --- | --- | --- |
| `gem`, `Rails engine`, `command-line program` | the `summary` of the gemspec; else its `description` | the description of its entry file `lib/<name>.rb` (a `-` in the name also tries `lib/<a>/<b>.rb`) |
| `Rails app` | none | the doc comment of `module <App>` in `config/application.rb`, else of its `class Application` |
| `Rack app` | none | the file comment of `config.ru` (step 4 below) |
| `Ruby program` | none | the description of its entry file: the first of `main.rb`, `app.rb`, `<folder>.rb`, then the same in `lib/` |
| folder | none | the description of its namespace file: the kept file `<folder>.rb` beside it |
| file | none | below |

**The doc comment of a declaration** is the run of `#` lines that ends on
the line just before the `class` or `module` line, each line directly
under the one before it, with no empty line (the rule of RDoc and YARD,
and of the comment group of Go, 05b).

**The description of a file** (D405):

1. Skip each line that is for a tool and never a description: a `#!`
   line; a magic comment (`# frozen_string_literal:`, `# encoding:`,
   `# coding:`, `# -*- … -*-`, `# typed:`, `# warn_indent:`,
   `# shareable_constant_value:`); a line that holds `rubocop:`,
   `standard:`, `:nodoc:`, `@generated`, `SPDX`, `@license` or
   `copyright` (in any case). Such a line also ends a run.
2. **The own declaration** is the `class` or `module` whose full name the
   path of the file names (27c, "The name of a path"): in
   `app/services/billing/refund.rb`, the `class Refund` inside
   `module Billing`, or `class Billing::Refund`. Its doc comment is the
   description.
3. Else, the doc comment of the first `class` or `module` at the top
   level of the file.
4. Else, the first comment of the file, before any code, when an empty
   line or nothing comes after it (a script, `config.ru`).
5. A section divider is never a description (D396): the first line of
   text, without `#`, starts with two or more of `─ ━ - = * # ~ _`.
6. Remove the `#` and one space after it. The text stops at the first
   line that starts with `@` (a YARD tag). `=begin … =end` is not read.

A comment with an empty line before `class` is no description, as in
Go. The core cuts the first sentence (02b). With no comment, the map says
"no description yet" (D52). The reader never makes a text from a
name.

Example (made up): `app/models/order.rb` holds
`# frozen_string_literal: true` · (empty) · `# One purchase of a customer:
its lines, its total and its state.` · `class Order < ApplicationRecord`.
The description is `One purchase of a customer: its lines, its total and
its state.`

# The description template (removed)

**No longer true from `0.1.0-alpha.19`** (D590, D591): there is no template. This
section is the record of the old releases.

**(D405)** Ruby has one form for each template, as Rust and Go (23a,
D352): the form that RDoc and YARD read.

| Template | Ruby file | gem | Rails app |
| --- | --- | --- | --- |
| Doc comment, Plain comment, Custom | `# {description}` directly above the class or module that the file is named after | `spec.summary = "{description}"` | `# {description}` directly above `module <App>` in `config/application.rb` |

- A custom template is a JavaScript comment (D353); it does not apply to
  Ruby.
- **The proposed part** (D351) counts a Ruby file as a file part, after
  the JavaScript and TypeScript files.
- **The preview** (23b, "The top of a file"): the added lines go directly
  above the own declaration (after the magic comment and the `require`
  lines), not at line 1. The answer of `GET /top/<stable name>` uses the
  fields of D397: `above` counts the lines before the own declaration (or
  before the first declaration; 0 for a file with none); when that line
  is below line 6, the list starts 2 lines above it (`from`) and the
  preview shows `…` first. `form` is `ruby`.
- The words of the template view name Ruby only when the repository has
  a Ruby part (23a).

# The hook, CI and AGENTS.md (replaced)

**No longer true from `0.1.0-alpha.19`** (D590, D591): each line names `ikarita
describe` ([10b](/spec/10b-commands-map-check.md)). This section is the
record of the old releases.

The line of D354 names the place:

| Part | Line |
| --- | --- |
| a Ruby file | `ikarita: no description: app/models/order.rb. Write a # comment directly above its class or module, as ikarita.toml says.` |
| a gem | `ikarita: no description: gems/auth. Write the summary in auth.gemspec.` |
| a Rails app | `ikarita: no description: shop. Write a # comment directly above module Shop in config/application.rb.` |

The block of `AGENTS.md` (D355, after a template) gets one sentence:
`In a Ruby file, write it as # lines directly above the class or module
of the file.`

# The skill (replaced)

**No longer true from `0.1.0-alpha.19`** (D590, D591): the skill has one way for each
language ([15](/spec/15-skill.md)).

**(D405)** One bullet after the bullet of Vue, Svelte and Astro in "Write
a missing description" (15). The sentence on the languages that the map
does not read then names only Python and PHP. The skill stays at most
100 lines (D344): the build worker shortens other sentences if needed,
with no rule removed (as D398).

```markdown
- Ruby: `#` lines directly above the class or module of the file, with no
  empty line; a Rails app: above `module <App>`; a gem: its gemspec `summary`.
```

The build shortened item 4 of "Before you change code" and the item of
Rust to keep the skill at 100 lines, with no rule removed; the hook line
names `config/application.rb` and the magic comment needs no word, as it
is never directly above the class.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D404 | What the reader keeps; What is left out |
| D405 | Descriptions; The description template; The hook; The skill |
| D406 | What is left out (packaging) |
| D425, D431 | Folders and files (the known folders of Rails) |
| D52, D126, D203, D205, D222, D243, D351, D352, D354, D355, D396, D397 | Folders and files; Descriptions; The template |

# Related

- [The Ruby reader](/spec/27a-ruby-reader.md)
- [The relations](/spec/27c-ruby-relations.md)
- [The JavaScript reader: inside an App](/spec/19b-js-inside.md)
- [Description templates](/spec/23a-description-templates.md)
- [The skill](/spec/15-skill.md)
