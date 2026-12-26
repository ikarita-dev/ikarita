---
type: Part
title: "module ikarita-core::differs"
description: "What each address does now that it did not do before (36b): the ways of the addresses at two points of the code, and what is different between them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::differs`

# module `ikarita-core::differs`

- Kind: module
- Code: [`crates/core/src/differs.rs`](../../../../crates/core/src/differs.rs)

## What it does

> What each address does now that it did not do before (36b): the ways of the addresses at two points of the code, and what is different between them.
>
> It works for each reader that gives the way of an address (35a): nothing
> here knows a language or a framework.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/differs.rs:8`](../../../../crates/core/src/differs.rs#L8)
- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/differs.rs:10`](../../../../crates/core/src/differs.rs#L10)
- [module `ikarita-core::change`](change.md) · approximate · `use` line · [`crates/core/src/differs.rs:11`](../../../../crates/core/src/differs.rs#L11)
- [module `ikarita-core::code_text`](code_text.md) · approximate · `use` line · [`crates/core/src/differs.rs:12`](../../../../crates/core/src/differs.rs#L12)
- [module `ikarita-core::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/core/src/differs.rs:13`](../../../../crates/core/src/differs.rs#L13)
- [module `ikarita-core::error`](error.md) · approximate · `use` line · [`crates/core/src/differs.rs:14`](../../../../crates/core/src/differs.rs#L14)
- [module `ikarita-core::reach`](reach.md) · approximate · `use` line, path in the code · [`crates/core/src/differs.rs:15`](../../../../crates/core/src/differs.rs#L15)
- [module `ikarita-core::request`](request.md) · approximate · `use` line · [`crates/core/src/differs.rs:16`](../../../../crates/core/src/differs.rs#L16)
- [module `ikarita-core::source`](source.md) · approximate · `use` line · [`crates/core/src/differs.rs:17`](../../../../crates/core/src/differs.rs#L17)

Indirect: 27 more parts, through the parts above.

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 1 relation of a part inside · [`src/commands/open/differs.rs:9`](../../../../src/commands/open/differs.rs#L9)
- [module `ikarita-core::touched`](touched.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/touched.rs:11`](../../../../crates/core/src/touched.rs#L11)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_core__touched["module touched"]:::outside
  subgraph crate__ikarita_core__differs ["module differs"]
    crate__ikarita_core__differs__plain["module plain"]
  end
  crate__ikarita_core__touched -.-> crate__ikarita_core__differs__plain
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::differs::plain`](differs/plain.md) · One address at two points of the code (36b): the names of its parameters do not count. · uses 0, used by 1
