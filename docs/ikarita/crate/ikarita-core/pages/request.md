---
type: Part
title: "module ikarita-core::pages::request"
description: "The path of a request on the README page (33b, \"The committed map and a share\"): for each App with stations, where a request comes in, which code answers it, where the data is and which folders give the pages and the files for the browser."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::request`

# module `ikarita-core::pages::request`

- Kind: module
- Code: [`crates/core/src/pages/request.rs`](../../../../../crates/core/src/pages/request.rs)

## What it does

> The path of a request on the README page (33b, "The committed map and a
> share"): for each App with stations, where a request comes in, which code
> answers it, where the data is and which folders give the pages and the
> files for the browser.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/pages/request.rs:8`](../../../../../crates/core/src/pages/request.rs#L8)
- [module `ikarita-core::pages::readme`](readme.md) · approximate · `use` line · [`crates/core/src/pages/request.rs:10`](../../../../../crates/core/src/pages/request.rs#L10)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/pages/request.rs:12`](../../../../../crates/core/src/pages/request.rs#L12)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-core::pages::readme`](readme.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:8`](../../../../../crates/core/src/pages/readme.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__readme["module readme"]
  crate__ikarita_core__pages__request["module request"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__request
  crate__ikarita_core__pages__request -.-> crate__ikarita_model
  crate__ikarita_core__pages__request -.-> crate__ikarita_core__pages__readme
  crate__ikarita_core__pages__request -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
