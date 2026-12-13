---
type: Part
title: "module ikarita-reader-wrangler::fields"
description: "The keys that the reader reads in one Wrangler file (06a): the scopes, the entries of each list, the Worker names, the entries of `notLookedFor`, and the errors of a key with a wrong value."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-wrangler`](../ikarita-reader-wrangler.md) › module `ikarita-reader-wrangler::fields`

# module `ikarita-reader-wrangler::fields`

- Kind: module
- Code: [`crates/reader-wrangler/src/fields.rs`](../../../../crates/reader-wrangler/src/fields.rs)

## What it does

> The keys that the reader reads in one Wrangler file (06a): the scopes,
> the entries of each list, the Worker names, the entries of
> `notLookedFor`, and the errors of a key with a wrong value.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/fields.rs:7`](../../../../crates/reader-wrangler/src/fields.rs#L7)
- [module `ikarita-reader-wrangler::entry`](entry.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/fields.rs:9`](../../../../crates/reader-wrangler/src/fields.rs#L9)
- [module `ikarita-reader-wrangler::tree`](tree.md) · approximate · `use` line, path in the code · [`crates/reader-wrangler/src/fields.rs:10`](../../../../crates/reader-wrangler/src/fields.rs#L10)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_wrangler__entry["module entry"]
  crate__ikarita_reader_wrangler__fields["module fields"]:::this
  crate__ikarita_reader_wrangler__tree["module tree"]
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_model
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__entry
  crate__ikarita_reader_wrangler__fields -.-> crate__ikarita_reader_wrangler__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
