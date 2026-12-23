---
type: Part
title: "module ikarita-reader-ruby::parse::address"
description: "The addresses of one Ruby file (22a, the address rule; 27e, \"Services by address\"; D419), from the strings, the calls and the bindings that the walk of `collect` keeps: the head of each argument of a request call and of each option of a client says which address the call reaches."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::address`

# module `ikarita-reader-ruby::parse::address`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/address.rs`](../../../../../crates/reader-ruby/src/parse/address.rs)

## What it does

> The addresses of one Ruby file (22a, the address rule; 27e, "Services
> by address"; D419), from the strings, the calls and the bindings that
> the walk of `collect` keeps:
> the head of each argument of a request call and of each option of a
> client says which address the call reaches. Only the host is kept.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/parse/address.rs:9`](../../../../../crates/reader-ruby/src/parse/address.rs#L9)
- [module `ikarita-reader-ruby::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/address.rs:13`](../../../../../crates/reader-ruby/src/parse/address.rs#L13)

## Used by

- [module `ikarita-reader-ruby::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-ruby/src/parse/reads.rs:8`](../../../../../crates/reader-ruby/src/parse/reads.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_ruby__parse__address["module address"]:::this
  crate__ikarita_reader_ruby__parse__collect["module collect"]
  crate__ikarita_reader_ruby__parse__reads["module reads"]
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_model
  crate__ikarita_reader_ruby__parse__address -.-> crate__ikarita_reader_ruby__parse__collect
  crate__ikarita_reader_ruby__parse__reads -.-> crate__ikarita_reader_ruby__parse__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
