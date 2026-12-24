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

## Used by

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line · [`crates/reader-ruby/src/apps.rs:11`](../../../../crates/reader-ruby/src/apps.rs#L11)
- [module `ikarita-reader-ruby::associations`](associations.md) · approximate · `use` line · [`crates/reader-ruby/src/associations.rs:10`](../../../../crates/reader-ruby/src/associations.rs#L10)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/child.rs:16`](../../../../crates/reader-ruby/src/child.rs#L16)
- [module `ikarita-reader-ruby::describe`](describe.md) · approximate · `use` line · [`crates/reader-ruby/src/describe.rs:12`](../../../../crates/reader-ruby/src/describe.rs#L12)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-ruby/src/entry_points.rs:18`](../../../../crates/reader-ruby/src/entry_points.rs#L18)
- [module `ikarita-reader-ruby::folders`](folders.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/folders.rs:11`](../../../../crates/reader-ruby/src/folders.rs#L11)
- [module `ikarita-reader-ruby::inflections`](inflections.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/inflections.rs:11`](../../../../crates/reader-ruby/src/inflections.rs#L11)
- [module `ikarita-reader-ruby::jobs`](jobs.md) · approximate · path in the code · [`crates/reader-ruby/src/jobs.rs:181`](../../../../crates/reader-ruby/src/jobs.rs#L181)
- [module `ikarita-reader-ruby::require`](require.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/require.rs:6`](../../../../crates/reader-ruby/src/require.rs#L6)
- [module `ikarita-reader-ruby::routes`](routes.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-ruby/src/routes.rs:18`](../../../../crates/reader-ruby/src/routes.rs#L18)
- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/services.rs:16`](../../../../crates/reader-ruby/src/services.rs#L16)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 9 parts inside, 1 related part outside and 10 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_ruby__parse ["module parse"]
    crate__ikarita_reader_ruby__parse__address["module address"]
    crate__ikarita_reader_ruby__parse__collect["module collect"]
    crate__ikarita_reader_ruby__parse__doc["module doc"]
    crate__ikarita_reader_ruby__parse__dsl["module dsl"]
    crate__ikarita_reader_ruby__parse__env["module env"]
    crate__ikarita_reader_ruby__parse__gemfile["module gemfile"]
    crate__ikarita_reader_ruby__parse__model["module model"]
    crate__ikarita_reader_ruby__parse__reads["module reads"]
    crate__ikarita_reader_ruby__parse__walk["module walk"]
  end
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_reader_ruby__parse__collect
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__dsl -.-> crate__ikarita_reader_ruby__parse__walk
  crate__ikarita_reader_ruby__parse__env -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__address
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__collect
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__doc
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__env
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::parse::dsl`](parse/dsl.md) · A Ruby file of calls as data (27e, "The routes", "The inflection rules"): `config/routes.rb`, `config/routes/<name>.rb` and `config/initializers/inflections.rb`. · uses 2, used by 0
- [module `ikarita-reader-ruby::parse::gemfile`](parse/gemfile.md) · The `Gemfile` and the `.gemspec` as data (27a, "The files that the reader reads as data"): only their literal forms, from the tree. · uses 0, used by 0
- [module `ikarita-reader-ruby::parse::reads`](parse/reads.md) · The calls of one Ruby file that read files (28a, "How a reader finds a content folder"; D505): the path of each call, as far as it is a fixed text. · uses 2, used by 0

### Row 2

- [module `ikarita-reader-ruby::parse::address`](parse/address.md) · The addresses of one Ruby file (22a, the address rule; 27e, "Services by address"; D419), from the strings, the calls and the bindings that the walk of `collect` keeps: the head of each argument of a request call and of each option of a client says which address the call reaches. · uses 2, used by 1
- [module `ikarita-reader-ruby::parse::collect`](parse/collect.md) · The second walk of the tree of a Ruby file: its strings, its calls and its bindings, for the addresses (27e) and for the paths that it reads (28a). · uses 0, used by 2
- [module `ikarita-reader-ruby::parse::doc`](parse/doc.md) · The comments of a Ruby file that can be a description (27b, "The description of a file"; D405): the `#` block directly above a `class` or `module` line, and the first comment of the file. · uses 0, used by 1
- [module `ikarita-reader-ruby::parse::env`](parse/env.md) · The reads of an environment variable (27c, "Variables"): `ENV["NAME"]`, `ENV.fetch("NAME")` with or without a default or a block, `ENV.key?("NAME")` and `ENV.include?("NAME")`; and the local addresses (27c, "Local addresses", D441). · uses 1, used by 1
- [module `ikarita-reader-ruby::parse::model`](parse/model.md) · The associations of a model and the methods of a file (27e, "The associations", "The routes"): each `belongs_to`, `has_one`, `has_many` and `has_and_belongs_to_many` with a symbol, and the line of each `def`, where a route places its action. · uses 0, used by 1
- [module `ikarita-reader-ruby::parse::walk`](parse/walk.md) · The walk of the tree of a code file (27c, "The references", "The resolution"; 27b, "Descriptions"): each `class` and `module` with its full name, each constant reference with the nesting around it, each `require` line, and the comments that fill a whole line. · uses 3, used by 1
