---
type: Part
title: "module ikarita-reader-ruby::parse::env"
description: "The reads of an environment variable (27c, \"Variables\"): `ENV[\"NAME\"]`, `ENV.fetch(\"NAME\")` with or without a default or a block, `ENV.key?(\"NAME\")` and `ENV.include?(\"NAME\")`; and the local addresses (27c, \"Local addresses\", D441)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::env`

# module `ikarita-reader-ruby::parse::env`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/env.rs`](../../../../../crates/reader-ruby/src/parse/env.rs)

## What it does

> The reads of an environment variable (27c, "Variables"): `ENV["NAME"]`,
> `ENV.fetch("NAME")` with or without a default or a block,
> `ENV.key?("NAME")` and `ENV.include?("NAME")`; and the local addresses
> (27c, "Local addresses", D441).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/env.rs:40`](../../../../../crates/reader-ruby/src/parse/env.rs#L40)

## Used by

- [module `ikarita-reader-ruby::parse::walk`](walk.md) · approximate · path in the code · [`crates/reader-ruby/src/parse/walk.rs:96`](../../../../../crates/reader-ruby/src/parse/walk.rs#L96)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse__env["module env"]:::this
  crate__ikarita_reader_ruby__parse__walk["module walk"]
  crate__ikarita_reader_ruby__parse__env -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__walk -.-> crate__ikarita_reader_ruby__parse__env
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
