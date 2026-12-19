---
type: Part
title: "module ikarita-reader-js::resolve"
description: "How a module name finds a file (19c, \"How a module name finds a file\"; D224): the first step that applies decides."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::resolve`

# module `ikarita-reader-js::resolve`

- Kind: module
- Code: [`crates/reader-js/src/resolve.rs`](../../../../crates/reader-js/src/resolve.rs)

## What it does

> How a module name finds a file (19c, "How a module name finds a
> file"; D224): the first step that applies decides. The reader never
> guesses: a name gives one file, an App, or an honest entry.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::alias`](alias.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/resolve.rs:7`](../../../../crates/reader-js/src/resolve.rs#L7)
- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/resolve.rs:8`](../../../../crates/reader-js/src/resolve.rs#L8)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/resolve.rs:9`](../../../../crates/reader-js/src/resolve.rs#L9)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/resolve.rs:10`](../../../../crates/reader-js/src/resolve.rs#L10)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line · [`crates/reader-js/src/resolve.rs:11`](../../../../crates/reader-js/src/resolve.rs#L11)

Indirect: 14 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/entries.rs:9`](../../../../crates/reader-js/src/entries.rs#L9)
- [module `ikarita-reader-js::entry`](entry.md) · approximate · `use` line · [`crates/reader-js/src/entry.rs:7`](../../../../crates/reader-js/src/entry.rs#L7)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/facts.rs:21`](../../../../crates/reader-js/src/facts.rs#L21)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/packages.rs:18`](../../../../crates/reader-js/src/packages.rs#L18)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/run.rs:15`](../../../../crates/reader-js/src/run.rs#L15)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__alias["module alias"]
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__entries["module entries"]
  crate__ikarita_reader_js__entry["module entry"]
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__resolve["module resolve"]:::this
  crate__ikarita_reader_js__run["module run"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__tsconfig["module tsconfig"]
  crate__ikarita_reader_js__entries -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__entry -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__alias
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__apps
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__scan
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__run -.-> crate__ikarita_reader_js__resolve
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_js__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_js__resolve ["module resolve"]
    crate__ikarita_reader_js__resolve__package["module package"]
  end
  crate__ikarita_reader_js__resolve__package -.-> crate__ikarita_reader_js__paths
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::resolve::package`](resolve/package.md) · The steps of the resolution that read a `package.json` (19c, steps 4 and 6): a key of `imports`, and a package of the repository with its `exports`, its fields and its `outDir`. · uses 1, used by 0
