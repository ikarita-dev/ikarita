---
type: Part
title: "module ikarita-reader-ruby::named"
description: "Finds the services that only the settings of a Rails app name: the ways to sign in with OmniAuth, and where production keeps its files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::named`

# module `ikarita-reader-ruby::named`

- Kind: module
- Code: [`crates/reader-ruby/src/named.rs`](../../../../crates/reader-ruby/src/named.rs)

## What it does

The description file:

> Finds the services that only the settings of a Rails app name: the ways to sign in with OmniAuth, and where production keeps its files. It reads names and never a key.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit a5d986e.

The doc comment:

> The services that only the settings of a Rails app name (33f, D898): the
> ways to sign in, and where the files of production are.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/named.rs:4`](../../../../crates/reader-ruby/src/named.rs#L4)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/named.rs:6`](../../../../crates/reader-ruby/src/named.rs#L6)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/named.rs:7`](../../../../crates/reader-ruby/src/named.rs#L7)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/named.rs:8`](../../../../crates/reader-ruby/src/named.rs#L8)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/services.rs:17`](../../../../crates/reader-ruby/src/services.rs#L17)

Indirect: 19 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__named["module named"]:::this
  crate__ikarita_reader_ruby__parse["module parse"]
  crate__ikarita_reader_ruby__paths["module paths"]
  crate__ikarita_reader_ruby__services["module services"]
  crate__ikarita_reader_ruby__named -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__named -.-> crate__ikarita_reader_ruby__child
  crate__ikarita_reader_ruby__named -.-> crate__ikarita_reader_ruby__parse
  crate__ikarita_reader_ruby__named -.-> crate__ikarita_reader_ruby__paths
  crate__ikarita_reader_ruby__services -.-> crate__ikarita_reader_ruby__named
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
