---
type: Part
title: "module ikarita-reader-rust::code::binding"
description: "The binding calls of one scope and its string constants (04c, \"Binding names\"): `env.d1(\"DB\")` gives a name, `env.d1(DB_BINDING)` gives a path that the relations resolve to a string constant (D363)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::binding`

# module `ikarita-reader-rust::code::binding`

- Kind: module
- Code: [`crates/reader-rust/src/code/binding.rs`](../../../../../crates/reader-rust/src/code/binding.rs)

## What it does

> The binding calls of one scope and its string constants (04c,
> "Binding names"): `env.d1("DB")` gives a name, `env.d1(DB_BINDING)`
> gives a path that the relations resolve to a string constant (D363).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code/binding.rs:7`](../../../../../crates/reader-rust/src/code/binding.rs#L7)
- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code/binding.rs:10`](../../../../../crates/reader-rust/src/code/binding.rs#L10)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/code/binding.rs:11`](../../../../../crates/reader-rust/src/code/binding.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code__binding["module binding"]:::this
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__binding -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
