---
type: Part
title: "module ikarita-core::request::work::words"
description: "The words of each row of the open folder of the helpers: a verb first, or a number of functions or of files."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::words`

# module `ikarita-core::request::work::words`

- Kind: module
- Code: [`crates/core/src/request/work/words.rs`](../../../../../../crates/core/src/request/work/words.rs)

## What it does

> The words of each row of the open folder of the helpers: a verb first, or a number of functions or of files.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::flow`](../../flow.md) · approximate · `use` line · [`crates/core/src/request/work/words.rs:4`](../../../../../../crates/core/src/request/work/words.rs#L4)
- [module `ikarita-core::request::numbers`](../numbers.md) · approximate · `use` line · [`crates/core/src/request/work/words.rs:5`](../../../../../../crates/core/src/request/work/words.rs#L5)
- [module `ikarita-core::request::work::files`](files.md) · approximate · `use` line · [`crates/core/src/request/work/words.rs:3`](../../../../../../crates/core/src/request/work/words.rs#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::work::files`](files.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/files.rs:8`](../../../../../../crates/core/src/request/work/files.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__request__numbers["module numbers"]:::outside
  crate__ikarita_core__request__work__files["module files"]
  crate__ikarita_core__request__work__words["module words"]:::this
  crate__ikarita_core__request__work__files -.-> crate__ikarita_core__request__work__words
  crate__ikarita_core__request__work__words -.-> crate__ikarita_core__flow
  crate__ikarita_core__request__work__words -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__work__words -.-> crate__ikarita_core__request__work__files
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
