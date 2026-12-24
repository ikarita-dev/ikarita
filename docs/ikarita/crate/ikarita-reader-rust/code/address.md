---
type: Part
title: "module ikarita-reader-rust::code::address"
description: "The addresses of one scope (22a, D301 to D305): each string literal of the code that is no attribute and no test, also at the first level of a macro; the request calls and the head of their arguments, through the bindings of the same function and the `const` and `static` items of the scope, at most 4 names."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::address`

# module `ikarita-reader-rust::code::address`

- Kind: module
- Code: [`crates/reader-rust/src/code/address.rs`](../../../../../crates/reader-rust/src/code/address.rs)

## What it does

> The addresses of one scope (22a, D301 to D305): each string literal of
> the code that is no attribute and no test, also at the first level of a
> macro; the request calls and the head of their arguments, through the
> bindings of the same function and the `const` and `static` items of the
> scope, at most 4 names. Only the host of an address is kept.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code/address.rs:9`](../../../../../crates/reader-rust/src/code/address.rs#L9)
- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code/address.rs:17`](../../../../../crates/reader-rust/src/code/address.rs#L17)
- [module `ikarita-reader-rust::code::env`](env.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/code/address/head.rs:12`](../../../../../crates/reader-rust/src/code/address/head.rs#L12)

## Used by

- [module `ikarita-reader-rust::code::folders`](folders.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code/folders.rs:16`](../../../../../crates/reader-rust/src/code/folders.rs#L16)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code__address["module address"]:::this
  crate__ikarita_reader_rust__code__env["module env"]
  crate__ikarita_reader_rust__code__folders["module folders"]
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__address -.-> crate__ikarita_reader_rust__code__env
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_rust__code__env["module env"]:::outside
  subgraph crate__ikarita_reader_rust__code__address ["module address"]
    crate__ikarita_reader_rust__code__address__head["module head"]
  end
  crate__ikarita_reader_rust__code__address__head -.-> crate__ikarita_reader_rust__code__env
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::code::address::head`](address/head.md) · The head of an expression (22a, "The request rule"): its address at the start, through a format string, `+`, `unwrap_or`, the first argument of a call or a macro, a method call on a value, and the bindings of the function and of the scope, at most 4 names. · uses 1, used by 0
