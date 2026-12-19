---
type: Part
title: "module ikarita-reader-ruby::parse::address"
description: "The addresses of one Ruby file (22a, the address rule; 27e, \"Services by address\"; D419)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::address`

# module `ikarita-reader-ruby::parse::address`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/address.rs`](../../../../../crates/reader-ruby/src/parse/address.rs)

## What it does

> The addresses of one Ruby file (22a, the address rule; 27e, "Services
> by address"; D419). A second walk of the tree, only for a file whose
> text holds `://`, keeps its strings, its calls and its bindings; then
> the head of each argument of a request call and of each option of a
> client says which address the call reaches. Only the host is kept.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/address.rs:9`](../../../../../crates/reader-ruby/src/parse/address.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse__address["module address"]:::this
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
