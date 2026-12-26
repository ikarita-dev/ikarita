---
type: Part
title: "module ikarita-core::flow::browser"
description: "Finds the folders of scripts, styles and pictures that a request picture shows beside the pages."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::browser`

# module `ikarita-core::flow::browser`

- Kind: module
- Code: [`crates/core/src/flow/browser.rs`](../../../../../crates/core/src/flow/browser.rs)

## What it does

The description file:

> Finds the folders of scripts, styles and pictures that a request picture shows beside the pages. It gives one box for each folder that the app serves, and never one that holds code of the picture.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 998f1a4.

The doc comment:

> The folders of the files for the browser (33c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/browser.rs:6`](../../../../../crates/core/src/flow/browser.rs#L6)
- [module `ikarita-core::folder_parts`](../folder_parts.md) · approximate · `use` line · [`crates/core/src/flow/browser.rs:9`](../../../../../crates/core/src/flow/browser.rs#L9)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/browser.rs:10`](../../../../../crates/core/src/flow/browser.rs#L10)

## Used by

- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:14`](../../../../../crates/core/src/flow/facts.rs#L14)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__browser["module browser"]:::this
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__folder_Uparts["module folder_parts"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__browser -.-> crate__ikarita_model
  crate__ikarita_core__flow__browser -.-> crate__ikarita_core__folder_Uparts
  crate__ikarita_core__flow__browser -.-> crate__ikarita_core__request
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__browser
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
