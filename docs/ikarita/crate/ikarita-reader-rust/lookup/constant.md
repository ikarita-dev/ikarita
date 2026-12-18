---
type: Part
title: "module ikarita-reader-rust::lookup::constant"
description: "The module of a string constant (04c, \"Binding names\", D363): the module X that the names before the last name of a path name, with its last name N. The walk must not stop early."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::lookup`](../lookup.md) › module `ikarita-reader-rust::lookup::constant`

# module `ikarita-reader-rust::lookup::constant`

- Kind: module
- Code: [`crates/reader-rust/src/lookup/constant.rs`](../../../../../crates/reader-rust/src/lookup/constant.rs)

## What it does

> The module of a string constant (04c, "Binding names", D363): the
> module X that the names before the last name of a path name, with its
> last name N. The walk must not stop early. A path of one name is in
> the module M of the call, or is the alias of a `use` path.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/lookup/constant.rs:7`](../../../../../crates/reader-rust/src/lookup/constant.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__lookup__constant["module constant"]:::this
  crate__ikarita_reader_rust__lookup__constant -.-> crate__ikarita_reader_rust__code
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
