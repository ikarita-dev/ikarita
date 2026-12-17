---
type: Part
title: "module ikarita-reader-js::entries"
description: "What the TypeScript and JavaScript reader did not look for (19a, \"The entries of what the map did not look for\"; D46): the texts, and the entries of the imports that give no relation."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::entries`

# module `ikarita-reader-js::entries`

- Kind: module
- Code: [`crates/reader-js/src/entries.rs`](../../../../crates/reader-js/src/entries.rs)

## What it does

> What the TypeScript and JavaScript reader did not look for (19a, "The
> entries of what the map did not look for"; D46): the texts, and the
> entries of the imports that give no relation.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-js/src/entries.rs:7`](../../../../crates/reader-js/src/entries.rs#L7)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/entries.rs:9`](../../../../crates/reader-js/src/entries.rs#L9)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/facts.rs:15`](../../../../crates/reader-js/src/facts.rs#L15)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line · [`crates/reader-js/src/packages.rs:14`](../../../../crates/reader-js/src/packages.rs#L14)
- [module `ikarita-reader-js::vercel`](vercel.md) · approximate · `use` line · [`crates/reader-js/src/vercel.rs:14`](../../../../crates/reader-js/src/vercel.rs#L14)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__entries["module entries"]:::this
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__resolve["module resolve"]
  crate__ikarita_reader_js__vercel["module vercel"]
  crate__ikarita_reader_js__entries -.-> crate__ikarita_model
  crate__ikarita_reader_js__entries -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__entries
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__entries
  crate__ikarita_reader_js__vercel -.-> crate__ikarita_reader_js__entries
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
