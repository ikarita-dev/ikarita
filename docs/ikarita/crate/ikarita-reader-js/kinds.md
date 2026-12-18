---
type: Part
title: "module ikarita-reader-js::kinds"
description: "The kinds of the parts of the TypeScript and JavaScript reader (19a, 19b; D204, D220): an App, its folders and its code files, and the job of a route of `vercel.json` (21c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::kinds`

# module `ikarita-reader-js::kinds`

- Kind: module
- Code: [`crates/reader-js/src/kinds.rs`](../../../../crates/reader-js/src/kinds.rs)

## What it does

> The kinds of the parts of the TypeScript and JavaScript reader (19a,
> 19b; D204, D220): an App, its folders and its code files, and the job
> of a route of `vercel.json` (21c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/kinds.rs:5`](../../../../crates/reader-js/src/kinds.rs#L5)

## Used by

- [module `ikarita-reader-js::calls`](calls.md) · approximate · `use` line · [`crates/reader-js/src/calls.rs:15`](../../../../crates/reader-js/src/calls.rs#L15)
- [module `ikarita-reader-js::facts`](facts.md) · approximate · `use` line · [`crates/reader-js/src/facts.rs:18`](../../../../crates/reader-js/src/facts.rs#L18)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line · [`crates/reader-js/src/packages.rs:15`](../../../../crates/reader-js/src/packages.rs#L15)
- [module `ikarita-reader-js::parts`](parts.md) · approximate · `use` line · [`crates/reader-js/src/parts.rs:15`](../../../../crates/reader-js/src/parts.rs#L15)
- [module `ikarita-reader-js::vercel`](vercel.md) · approximate · `use` line · [`crates/reader-js/src/vercel.rs:15`](../../../../crates/reader-js/src/vercel.rs#L15)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__calls["module calls"]
  crate__ikarita_reader_js__facts["module facts"]
  crate__ikarita_reader_js__kinds["module kinds"]:::this
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__parts["module parts"]
  crate__ikarita_reader_js__vercel["module vercel"]
  crate__ikarita_reader_js__calls -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__facts -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__parts -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__vercel -.-> crate__ikarita_reader_js__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
