---
type: Part
title: "module ikarita-core::pages::to_check"
description: "Writes in the committed map which addresses to check after a change of a file: a template, a controller, a model, or each file of a Go package."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::to_check`

# module `ikarita-core::pages::to_check`

- Kind: module
- Code: [`crates/core/src/pages/to_check.rs`](../../../../../crates/core/src/pages/to_check.rs)

## What it does

The description file:

> Writes in the committed map which addresses to check after a change of a file: a template, a controller, a model, or each file of a Go package. A list with more than 16 addresses is one sentence, so a new route does not change many pages.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit bd2454f. The code changed after this text.

The doc comment:

> "Addresses to check" of a page (09c, D791): the routes that use a file, so that an agent reads what to check before it changes the code.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/pages/to_check.rs:6`](../../../../../crates/core/src/pages/to_check.rs#L6)
- [module `ikarita-core::pages::text`](text.md) · approximate · `use` line · [`crates/core/src/pages/to_check.rs:8`](../../../../../crates/core/src/pages/to_check.rs#L8)
- [module `ikarita-core::reach`](../reach.md) · approximate · `use` line · [`crates/core/src/pages/to_check.rs:10`](../../../../../crates/core/src/pages/to_check.rs#L10)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/pages/to_check.rs:11`](../../../../../crates/core/src/pages/to_check.rs#L11)

## Used by

- [module `ikarita-core::pages::part_page`](part_page.md) · approximate · `use` line · [`crates/core/src/pages/part_page.rs:13`](../../../../../crates/core/src/pages/part_page.rs#L13)
- [module `ikarita-core::pages::readme`](readme.md) · approximate · `use` line · [`crates/core/src/pages/readme.rs:10`](../../../../../crates/core/src/pages/readme.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__pages__part_Upage["module part_page"]
  crate__ikarita_core__pages__readme["module readme"]
  crate__ikarita_core__pages__text["module text"]
  crate__ikarita_core__pages__to_Ucheck["module to_check"]:::this
  crate__ikarita_core__reach["module reach"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__pages__part_Upage -.-> crate__ikarita_core__pages__to_Ucheck
  crate__ikarita_core__pages__readme -.-> crate__ikarita_core__pages__to_Ucheck
  crate__ikarita_core__pages__to_Ucheck -.-> crate__ikarita_model
  crate__ikarita_core__pages__to_Ucheck -.-> crate__ikarita_core__pages__text
  crate__ikarita_core__pages__to_Ucheck -.-> crate__ikarita_core__reach
  crate__ikarita_core__pages__to_Ucheck -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
