---
type: Part
title: "module ikarita::readers"
description: "The fixed list of readers (16a, 03a, D75): the core gets it as an argument, so it does not depend on a reader."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::readers`

# module `ikarita::readers`

- Kind: module
- Code: [`src/readers.rs`](../../../../src/readers.rs)

## What it does

> The fixed list of readers (16a, 03a, D75): the core gets it as an
> argument, so it does not depend on a reader. Each build step of a
> reader adds its reader here, in reader order.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/readers.rs:5`](../../../../src/readers.rs#L5)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · `use` line · [`src/readers.rs:6`](../../../../src/readers.rs#L6)

## Used by

- [module `ikarita::commands`](commands.md) · approximate · path in the code · [`src/commands.rs:123`](../../../../src/commands.rs#L123)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/parse_child.rs:47`](../../../../src/parse_child.rs#L47)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__parse_Uchild["module parse_child"]
  crate__ikarita__readers["module readers"]:::this
  crate__ikarita__commands -.-> crate__ikarita__readers
  crate__ikarita__parse_Uchild -.-> crate__ikarita__readers
  crate__ikarita__readers -.-> crate__ikarita_model
  crate__ikarita__readers -.-> crate__ikarita_reader_js
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
