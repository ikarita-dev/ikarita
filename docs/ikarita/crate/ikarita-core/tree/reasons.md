---
type: Part
title: "module ikarita-core::tree::reasons"
description: "Says for each file why it has no part on the map: the reason of a reader, the part that has it, its folder or its name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::tree`](../tree.md) › module `ikarita-core::tree::reasons`

# module `ikarita-core::tree::reasons`

- Kind: module
- Code: [`crates/core/src/tree/reasons.rs`](../../../../../crates/core/src/tree/reasons.rs)

## What it does

The description file:

> Says for each file why it has no part on the map: the reason of a reader, the part that has it, its folder or its name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit a90815d. The code changed after this text.

The doc comment:

> Why each file has no box of its own (12d, "The reasons"; D754): what a
> reader says, the part that has the file, the name of a known folder,
> and what the file is by its name. A file that none of them knows says
> that the tool does not read it: the list never guesses.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:8`](../../../../../crates/core/src/tree/reasons.rs#L8)
- [module `ikarita-core::not_read`](../not_read.md) · approximate · `use` line · [`crates/core/src/tree/reasons.rs:14`](../../../../../crates/core/src/tree/reasons.rs#L14)
- [module `ikarita-core::request`](../request.md) · approximate · path in the code · [`crates/core/src/tree/reasons.rs:122`](../../../../../crates/core/src/tree/reasons.rs#L122)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/tree/reasons.rs:15`](../../../../../crates/core/src/tree/reasons.rs#L15)
- [module `ikarita-core::tree::words`](words.md) · approximate · `use` line · [`crates/core/src/tree/reasons.rs:12`](../../../../../crates/core/src/tree/reasons.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__not_Uread["module not_read"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__tree__reasons["module reasons"]:::this
  crate__ikarita_core__tree__words["module words"]
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_model
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__request
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__run
  crate__ikarita_core__tree__reasons -.-> crate__ikarita_core__tree__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
