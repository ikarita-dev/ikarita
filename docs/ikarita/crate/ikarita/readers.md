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

## Used by

- [module `ikarita::commands`](commands.md) · approximate · path in the code · [`src/commands.rs:137`](../../../../src/commands.rs#L137)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · path in the code · [`src/comment_reader.rs:36`](../../../../src/comment_reader.rs#L36)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/parse_child.rs:49`](../../../../src/parse_child.rs#L49)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__comment_Ureader["module comment_reader"]
  crate__ikarita__parse_Uchild["module parse_child"]
  crate__ikarita__readers["module readers"]:::this
  crate__ikarita__commands -.-> crate__ikarita__readers
  crate__ikarita__comment_Ureader -.-> crate__ikarita__readers
  crate__ikarita__parse_Uchild -.-> crate__ikarita__readers
  crate__ikarita__readers -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
