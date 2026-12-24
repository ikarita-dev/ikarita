---
type: Part
title: "module ikarita-reader-ruby::routes"
description: "The routes of a Rails app or engine (27e, \"The routes\"; D415): the calls of `config/routes.rb` and of each `config/routes/<name>.rb` that a `draw :name` names, as data, with the scopes of Rails around them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::routes`

# module `ikarita-reader-ruby::routes`

- Kind: module
- Code: [`crates/reader-ruby/src/routes.rs`](../../../../crates/reader-ruby/src/routes.rs)

## What it does

> The routes of a Rails app or engine (27e, "The routes"; D415): the
> calls of `config/routes.rb` and of each `config/routes/<name>.rb` that
> a `draw :name` names, as data, with the scopes of Rails around them.
> Each route gives its methods, its path as Rails writes it (no
> `(.:format)`), its controller as a path (`admin/orders`) and its
> action. Nothing runs: both branches of an `if` count.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/routes.rs:14`](../../../../crates/reader-ruby/src/routes.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-ruby/src/routes.rs:15`](../../../../crates/reader-ruby/src/routes.rs#L15)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line · [`crates/reader-ruby/src/routes.rs:17`](../../../../crates/reader-ruby/src/routes.rs#L17)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-ruby/src/routes.rs:18`](../../../../crates/reader-ruby/src/routes.rs#L18)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · path in the code · [`crates/reader-ruby/src/entries.rs:60`](../../../../crates/reader-ruby/src/entries.rs#L60)
- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entry_points.rs:21`](../../../../crates/reader-ruby/src/entry_points.rs#L21)
- [module `ikarita-reader-ruby::inflections`](inflections.md) · approximate · `use` line · [`crates/reader-ruby/src/inflections.rs:12`](../../../../crates/reader-ruby/src/inflections.rs#L12)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__entries["module entries"]
  crate__ikarita_reader_ruby__entry_Upoints["module entry_points"]
  crate__ikarita_reader_ruby__inflections["module inflections"]
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__routes["module routes"]:::this
  crate__ikarita_reader_ruby__entries -.-> crate__ikarita_reader_ruby__routes
  crate__ikarita_reader_ruby__entry_Upoints -.-> crate__ikarita_reader_ruby__routes
  crate__ikarita_reader_ruby__inflections -.-> crate__ikarita_reader_ruby__routes
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_jsonc
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_reader_ruby__entries
  crate__ikarita_reader_ruby__routes -.-> crate__ikarita_reader_ruby__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_ruby__routes ["module routes"]
    crate__ikarita_reader_ruby__routes__resources["module resources"]
    crate__ikarita_reader_ruby__routes__scope["module scope"]
    crate__ikarita_reader_ruby__routes__verbs["module verbs"]
  end
  crate__ikarita_reader_ruby__routes__resources -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__resources -.-> crate__ikarita_reader_ruby__routes__scope
  crate__ikarita_reader_ruby__routes__scope -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__routes__scope -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__routes__verbs -.-> crate__ikarita_reader_ruby__routes__scope
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::routes::resources`](routes/resources.md) · `resources :x` and `resource :x` (27e, "The routes"): the seven actions of Rails with `only:` and `except:`, the options `controller:`, `path:`, `param:`, `module:`, `shallow:` and `concerns:`, and the block of nested routes. · uses 2, used by 0
- [module `ikarita-reader-ruby::routes::verbs`](routes/verbs.md) · The calls of one route (27e, "The routes"): `get`, `post`, `patch`, `put`, `delete`, `match`, `root` and `mount`. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-ruby::routes::scope`](routes/scope.md) · The scope of a block of routes (27e, "The routes"): the path before each route, the folder of the controllers (`module`), the controller of a `controller :x do` or of a resource, the resource around, and the rule of `shallow`. · uses 2, used by 2
