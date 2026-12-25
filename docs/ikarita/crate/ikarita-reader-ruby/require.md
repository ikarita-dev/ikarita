---
type: Part
title: "module ikarita-reader-ruby::require"
description: "The file of a `require` line (27c, \"require_relative, require and autoload\"): `require_relative` from the folder of the file, `require` from the load folders of the App, `load` from the App folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::require`

# module `ikarita-reader-ruby::require`

- Kind: module
- Code: [`crates/reader-ruby/src/require.rs`](../../../../crates/reader-ruby/src/require.rs)

## What it does

> The file of a `require` line (27c, "require_relative, require and
> autoload"): `require_relative` from the folder of the file, `require`
> from the load folders of the App, `load` from the App folder.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line · [`crates/reader-ruby/src/require.rs:5`](../../../../crates/reader-ruby/src/require.rs#L5)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/require.rs:6`](../../../../crates/reader-ruby/src/require.rs#L6)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/require.rs:7`](../../../../crates/reader-ruby/src/require.rs#L7)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line · [`crates/reader-ruby/src/require.rs:8`](../../../../crates/reader-ruby/src/require.rs#L8)

Indirect: 17 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/run.rs:16`](../../../../crates/reader-ruby/src/run.rs#L16)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__apps["module apps"]
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__require["module require"]:::this
  crate__ikarita_reader_ruby__run["module run"]
  crate__ikarita_reader_ruby__word["module word"]
  crate__ikarita_reader_ruby__require -.-> crate__ikarita_reader_ruby__apps
  crate__ikarita_reader_ruby__require -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__require -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__require -.-> crate__ikarita_reader_ruby__word
  crate__ikarita_reader_ruby__run -.-> crate__ikarita_reader_ruby__require
  classDef this stroke-width:3px
```
