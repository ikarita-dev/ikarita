---
type: Part
title: "module ikarita-core::code_text"
description: "The text of the code of a file for its hash (29a, \"The hash of the code\"; D595): the text without its comments, without the empty lines and without the spaces at the end of a line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::code_text`

# module `ikarita-core::code_text`

- Kind: module
- Code: [`crates/core/src/code_text.rs`](../../../../crates/core/src/code_text.rs)

## What it does

> The text of the code of a file for its hash (29a, "The hash of the code"; D595): the text without its comments, without the empty lines and without the spaces at the end of a line. So a comment that comes or goes, with the empty lines around it, gives the same text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/code_text.rs:5`](../../../../crates/core/src/code_text.rs#L5)

## Used by

- [module `ikarita-core::differs`](differs.md) · approximate · `use` line · [`crates/core/src/differs.rs:12`](../../../../crates/core/src/differs.rs#L12)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line · [`crates/core/src/entries.rs:11`](../../../../crates/core/src/entries.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__code_Utext["module code_text"]:::this
  crate__ikarita_core__differs["module differs"]
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__code_Utext -.-> crate__ikarita_model
  crate__ikarita_core__differs -.-> crate__ikarita_core__code_Utext
  crate__ikarita_core__entries -.-> crate__ikarita_core__code_Utext
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
