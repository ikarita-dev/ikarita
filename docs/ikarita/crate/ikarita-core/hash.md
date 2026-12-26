---
type: Part
title: "module ikarita-core::hash"
description: "The hashes of the content of a part (07a, D34, D44): the lines of a file, the hash of a file, the oid of a Git LFS pointer and the hash of a span."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::hash`

# module `ikarita-core::hash`

- Kind: module
- Code: [`crates/core/src/hash.rs`](../../../../crates/core/src/hash.rs)

## What it does

> The hashes of the content of a part (07a, D34, D44): the lines of a
> file, the hash of a file, the oid of a Git LFS pointer and the hash of
> a span. They need only the bytes of the files, not git.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::content`](content.md) · approximate · `use` line, path in the code · [`crates/core/src/content.rs:11`](../../../../crates/core/src/content.rs#L11)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/core/src/entries.rs:11`](../../../../crates/core/src/entries.rs#L11)
- [module `ikarita-core::pages`](pages.md) · approximate · 1 relation of a part inside · [`crates/core/src/pages/names.rs:10`](../../../../crates/core/src/pages/names.rs#L10)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__content["module content"]
  crate__ikarita_core__entries["module entries"]
  crate__ikarita_core__hash["module hash"]:::this
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__content -.-> crate__ikarita_core__hash
  crate__ikarita_core__entries -.-> crate__ikarita_core__hash
  crate__ikarita_core__pages -.-> crate__ikarita_core__hash
  classDef this stroke-width:3px
```
