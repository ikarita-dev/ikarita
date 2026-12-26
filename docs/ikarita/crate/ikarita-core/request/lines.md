---
type: Part
title: "module ikarita-core::request::lines"
description: "The lines of the picture of a request: each relation shows between the two boxes that hold its ends, and the look of each line (33a, \"The words on the lines\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::lines`

# module `ikarita-core::request::lines`

- Kind: module
- Code: [`crates/core/src/request/lines.rs`](../../../../../crates/core/src/request/lines.rs)

## What it does

> The lines of the picture of a request: each relation shows between the
> two boxes that hold its ends, and the look of each line (33a, "The words
> on the lines").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/lines.rs:7`](../../../../../crates/core/src/request/lines.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/request/lines.rs:11`](../../../../../crates/core/src/request/lines.rs#L11)
- [module `ikarita-core::request::alone`](alone.md) · approximate · `use` line · [`crates/core/src/request/lines.rs:9`](../../../../../crates/core/src/request/lines.rs#L9)

Indirect: 22 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:12`](../../../../../crates/core/src/request/level.rs#L12)
- [module `ikarita-core::request::libraries`](libraries.md) · approximate · `use` line, path in the code · [`crates/core/src/request/libraries.rs:12`](../../../../../crates/core/src/request/libraries.rs#L12)
- [module `ikarita-core::request::work`](work.md) · approximate · `use` line · [`crates/core/src/request/work.rs:10`](../../../../../crates/core/src/request/work.rs#L10)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__alone["module alone"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__libraries["module libraries"]
  crate__ikarita_core__request__lines["module lines"]:::this
  crate__ikarita_core__request__work["module work"]
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__lines
  crate__ikarita_core__request__libraries -.-> crate__ikarita_core__request__lines
  crate__ikarita_core__request__lines -.-> crate__ikarita_model
  crate__ikarita_core__request__lines -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__lines -.-> crate__ikarita_core__request__alone
  crate__ikarita_core__request__work -.-> crate__ikarita_core__request__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
