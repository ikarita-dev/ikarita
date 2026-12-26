---
type: Part
title: "module ikarita-reader-ruby::parse"
description: "The parse of one code file with tree-sitter (27a, \"The parser\"; 27b, \"Descriptions\"; 27c, \"The references\"): its `class` and `module` declarations with their doc comments, its constant references with their nesting, its `require` lines, and its file comment."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::parse`

# module `ikarita-reader-ruby::parse`

- Kind: module
- Code: [`crates/reader-ruby/src/parse.rs`](../../../../crates/reader-ruby/src/parse.rs)

## What it does

> The parse of one code file with tree-sitter (27a, "The parser"; 27b,
> "Descriptions"; 27c, "The references"): its `class` and `module`
> declarations with their doc comments, its constant references with
> their nesting, its `require` lines, and its file comment. The tree is
> walked with a cursor, not by recursion.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 3 relations of parts inside · [`crates/reader-ruby/src/parse/address.rs:9`](../../../../crates/reader-ruby/src/parse/address.rs#L9)
- [module `ikarita-reader-ruby::index`](~69ndex.md) · approximate · path in the code · [`crates/reader-ruby/src/parse.rs:151`](../../../../crates/reader-ruby/src/parse.rs#L151)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line · [`crates/reader-ruby/src/apps.rs:11`](../../../../crates/reader-ruby/src/apps.rs#L11)
- [module `ikarita-reader-ruby::associations`](associations.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:10`](../../../../crates/reader-ruby/src/associations.rs#L10)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:16`](../../../../crates/reader-ruby/src/child.rs#L16)
- [module `ikarita-reader-ruby::comments`](comments.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/comments.rs:6`](../../../../crates/reader-ruby/src/comments.rs#L6)
- [module `ikarita-reader-ruby::describe`](describe.md) · approximate · `use` line · [`crates/reader-ruby/src/describe.rs:12`](../../../../crates/reader-ruby/src/describe.rs#L12)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:18`](../../../../crates/reader-ruby/src/entry_points.rs#L18)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/folders.rs:11`](../../../../crates/reader-ruby/src/folders.rs#L11)
- [module `ikarita-reader-ruby::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/index.rs:8`](../../../../crates/reader-ruby/src/index.rs#L8)
- [module `ikarita-reader-ruby::inflections`](inflections.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflections.rs:12`](../../../../crates/reader-ruby/src/inflections.rs#L12)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · path in the code · [`crates/reader-ruby/src/jobs.rs:188`](../../../../crates/reader-ruby/src/jobs.rs#L188)
- [module `ikarita-reader-ruby::mail`](mail.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/mail.rs:7`](../../../../crates/reader-ruby/src/mail.rs#L7)
- [module `ikarita-reader-ruby::named`](named.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/named.rs:7`](../../../../crates/reader-ruby/src/named.rs#L7)
- [module `ikarita-reader-ruby::request`](request.md) · approximate · 16 relations of parts inside · [`crates/reader-ruby/src/request/lines.rs:17`](../../../../crates/reader-ruby/src/request/lines.rs#L17)
- [module `ikarita-reader-ruby::require`](require.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/require.rs:6`](../../../../crates/reader-ruby/src/require.rs#L6)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-ruby/src/routes.rs:18`](../../../../crates/reader-ruby/src/routes.rs#L18)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/services.rs:18`](../../../../crates/reader-ruby/src/services.rs#L18)
- [module `ikarita-reader-ruby::tables`](tables.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/tables.rs:13`](../../../../crates/reader-ruby/src/tables.rs#L13)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 18 parts inside, 2 related parts outside and 20 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::parse::dsl`](parse/dsl.md) · A Ruby file of calls as data (27e, "The routes", "The inflection rules"): `config/routes.rb`, `config/routes/<name>.rb` and `config/initializers/inflections.rb`. · uses 2, used by 0
- [module `ikarita-reader-ruby::parse::gemfile`](parse/gemfile.md) · The `Gemfile` and the `.gemspec` as data (27a, "The files that the reader reads as data"): only their literal forms, from the tree. · uses 0, used by 0
- [module `ikarita-reader-ruby::parse::inside`](parse/inside.md) · What each method of a file does, for the path of a request (33h): the chains of calls (`Repair.finished.find`), what each name holds, and the macros of a class (`before_action :set_repair`). · uses 2, used by 0
- [module `ikarita-reader-ruby::parse::reads`](parse/reads.md) · The calls of one Ruby file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text. · uses 2, used by 0
- [module `ikarita-reader-ruby::parse::repair`](parse/repair.md) · Lets the reader see all of a Ruby file that uses one of two valid forms that the grammar refuses: a block argument with no name, and a method of one line that calls with no parentheses. · uses 0, used by 1
- [module `ikarita-reader-ruby::parse::views`](parse/views.md) · The Ruby code of a view (33h): the code of ERB with its lines, and the code of each line of Haml or Slim. · uses 0, used by 0

### Row 2

- [module `ikarita-reader-ruby::parse::walk`](parse/walk.md) · The walk of the tree of a code file (27c, "The references", "The resolution"; 27b, "Descriptions"): each `class` and `module` with its full name, each constant reference with the nesting around it, each `require` line, and the comments that fill a whole line. · uses 7, used by 0

### Row 3

- [module `ikarita-reader-ruby::parse::address`](parse/address.md) · The addresses of one Ruby file (22a, the address rule; 27e, "Services by address"; D419), from the strings, the calls and the bindings that the walk of `collect` keeps: the head of each argument of a request call and of each option of a client says which address the call reaches. · uses 2, used by 1
- [module `ikarita-reader-ruby::parse::chain`](parse/chain.md) · One chain of calls (33h): `Repair.finished.find(id)` has the root `Repair` and the calls `finished` and `find`. · uses 1, used by 1
- [module `ikarita-reader-ruby::parse::model`](parse/model.md) · The associations of a model and the methods of a file (27e, "The associations", "The routes"): each `belongs_to`, `has_one`, `has_many` and `has_and_belongs_to_many` with a symbol, and the line of each `def`, where a route places its action. · uses 1, used by 1
- [module `ikarita-reader-ruby::parse::redirects`](parse/redirects.md) · Whether an action always answers with a redirect, a head, data or another view that it names (33h): Rails then never shows the view with its name. · uses 1, used by 1

### Row 4

- [module `ikarita-reader-ruby::parse::autoload`](parse/autoload.md) · The folders that a Rails app loads beside `app/` and `lib/` (33h): `config.autoload_paths << Rails.root.join("extras")`. · uses 0, used by 1
- [module `ikarita-reader-ruby::parse::collect`](parse/collect.md) · The second walk of the tree of a Ruby file: its strings, its calls and its bindings, for the addresses (27e) and for the paths that it reads (28a). · uses 0, used by 2
- [module `ikarita-reader-ruby::parse::constant`](parse/constant.md) · Reads the path of a constant in Ruby code, for example Billing::Refund, for the walk of a file and for the calls of Rails. · uses 0, used by 4
- [module `ikarita-reader-ruby::parse::doc`](parse/doc.md) · The comments of a Ruby file that can be a description (27b, "The description of a file"; D405): the `#` block directly above a `class` or `module` line, and the first comment of the file. · uses 0, used by 1
- [module `ikarita-reader-ruby::parse::env`](parse/env.md) · The reads of an environment variable (27c, "Variables"): `ENV["NAME"]`, `ENV.fetch("NAME")` with or without a default or a block, `ENV.key?("NAME")` and `ENV.include?("NAME")`; and the local addresses (27c, "Local addresses", D441). · uses 1, used by 1
- [module `ikarita-reader-ruby::parse::settings`](parse/settings.md) · The settings that a file of code gives with `=` (33f): the table of a model, and how the app sends its e-mails. · uses 0, used by 1

### Row 5

- [module `ikarita-reader-ruby::parse::shown`](parse/shown.md) · The templates that a file of code names (33f): `render`, the partials of a stream, the layout of a class and the template of an e-mail. · uses 0, used by 2
