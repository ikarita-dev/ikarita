---
type: Part
title: "module ikarita-reader-rust::code::env"
description: "The environment variables that the code reads with a fixed name (21a, \"VariableFact\"): a call of `env::var`, `env::var_os` or `dotenvy::var`, the macros `env!` and `option_env!`, and the methods `secret` and `var` of the `Env` of the `worker` crate."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::env`

# module `ikarita-reader-rust::code::env`

- Kind: module
- Code: [`crates/reader-rust/src/code/env.rs`](../../../../../crates/reader-rust/src/code/env.rs)

## What it does

> The environment variables that the code reads with a fixed name (21a,
> "VariableFact"): a call of `env::var`, `env::var_os` or `dotenvy::var`,
> the macros `env!` and `option_env!`, and the methods `secret` and `var`
> of the `Env` of the `worker` crate. The name, never its value.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code/env.rs:8`](../../../../../crates/reader-rust/src/code/env.rs#L8)

## Used by

- [module `ikarita-reader-rust::code::address`](address.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/code/address/head.rs:12`](../../../../../crates/reader-rust/src/code/address/head.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code__address["module address"]
  crate__ikarita_reader_rust__code__env["module env"]:::this
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_reader_rust__code__env
  crate__ikarita_reader_rust__code__env -.-> crate__ikarita_reader_rust__attrs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
