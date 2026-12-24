---
type: Part
title: "module ikarita-reader-rust::code"
description: "What the relations need from the code of one scope (04c): the code of a file without the inline modules in it, or the body of one inline module."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::code`

# module `ikarita-reader-rust::code`

- Kind: module
- Code: [`crates/reader-rust/src/code.rs`](../../../../crates/reader-rust/src/code.rs)

## What it does

> What the relations need from the code of one scope (04c): the code of
> a file without the inline modules in it, or the body of one inline
> module. A scope holds its `use` paths, the other paths with two names
> or more, the binding calls and, at the top of a file, the items
> `extern crate x as y;`. The paths inside attributes, in a visibility
> and inside a macro call are not visited, and no test item is visited.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 4 relations of parts inside · [`crates/reader-rust/src/code/address.rs:9`](../../../../crates/reader-rust/src/code/address.rs#L9)
- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line, and 5 relations of parts inside · [`crates/reader-rust/src/code.rs:17`](../../../../crates/reader-rust/src/code.rs#L17)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/code.rs:18`](../../../../crates/reader-rust/src/code.rs#L18)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:90`](../../../../crates/reader-rust/src/entries.rs#L90)
- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/lookup.rs:14`](../../../../crates/reader-rust/src/lookup.rs#L14)
- [module `ikarita-reader-rust::packages`](packages.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/packages.rs:13`](../../../../crates/reader-rust/src/packages.rs#L13)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:10`](../../../../crates/reader-rust/src/parts.rs#L10)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-rust/src/patterns.rs:24`](../../../../crates/reader-rust/src/patterns.rs#L24)
- [module `ikarita-reader-rust::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/follow/index.rs:136`](../../../../crates/reader-rust/src/request/follow/index.rs#L136)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/source.rs:14`](../../../../crates/reader-rust/src/source.rs#L14)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/uses.rs:13`](../../../../crates/reader-rust/src/uses.rs#L13)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/walk.rs:13`](../../../../crates/reader-rust/src/walk.rs#L13)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 4 related parts outside and 14 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__patterns["module patterns"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  subgraph crate__ikarita_reader_rust__code ["module code"]
    crate__ikarita_reader_rust__code__address["module address"]
    crate__ikarita_reader_rust__code__binding["module binding"]
    crate__ikarita_reader_rust__code__budget["module budget"]
    crate__ikarita_reader_rust__code__env["module env"]
    crate__ikarita_reader_rust__code__expand["module expand"]
    crate__ikarita_reader_rust__code__folders["module folders"]
  end
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_reader_rust__code__env
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__code__env -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__expand -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__expand -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__address
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__budget
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__code__expand
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::code::binding`](code/binding.md) · The binding calls of one scope and its string constants (04c, "Binding names"): `env.d1("DB")` gives a name, `env.d1(DB_BINDING)` gives a path that the relations resolve to a string constant (D363). · uses 3, used by 0
- [module `ikarita-reader-rust::code::expand`](code/expand.md) · The expansion of a `use` tree into its paths (04c). · uses 2, used by 1
- [module `ikarita-reader-rust::code::folders`](code/folders.md) · The folders that one scope reads or serves (28a, "The second release"): the calls of `std::fs` and `tokio::fs`, `include_str!`, `include_bytes!`, `include_dir!`, `rust-embed`, and the static folders of tower-http, Actix, Rocket and Warp, with the path where the code serves each one. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-rust::code::address`](code/address.md) · The addresses of one scope (22a, D301 to D305): each string literal of the code that is no attribute and no test, also at the first level of a macro; the request calls and the head of their arguments, through the bindings of the same function and the `const` and `static` items of the scope, at most 4 names. · uses 3, used by 1
- [module `ikarita-reader-rust::code::budget`](code/budget.md) · The budget of paths of one file (04c, "The budget of paths"): the reader keeps at most `PATHS` code facts of one file, over all its scopes. · uses 0, used by 1
- [module `ikarita-reader-rust::code::env`](code/env.md) · The environment variables that the code reads with a fixed name (21a, "VariableFact"): a call of `env::var`, `env::var_os` or `dotenvy::var`, the macros `env!` and `option_env!`, and the methods `secret` and `var` of the `Env` of the `worker` crate. · uses 1, used by 1
