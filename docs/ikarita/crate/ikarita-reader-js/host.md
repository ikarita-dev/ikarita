---
type: Part
title: "module ikarita-reader-js::host"
description: "Finds the Rails or PHP app whose box takes the JavaScript of its folder, and says which folders belong to that app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::host`

# module `ikarita-reader-js::host`

- Kind: module
- Code: [`crates/reader-js/src/host.rs`](../../../../crates/reader-js/src/host.rs)

## What it does

> Finds the Rails or PHP app whose box takes the JavaScript of its folder, and says which folders belong to that app.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 131ce34. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/host.rs:1`](../../../../crates/reader-js/src/host.rs#L1)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/host.rs:2`](../../../../crates/reader-js/src/host.rs#L2)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/apps.rs:8`](../../../../crates/reader-js/src/apps.rs#L8)
- [module `ikarita-reader-js::browser`](browser.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/browser.rs:23`](../../../../crates/reader-js/src/browser.rs#L23)

Indirect: 20 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__apps["module apps"]
  crate__ikarita_reader_js__browser["module browser"]
  crate__ikarita_reader_js__host["module host"]:::this
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__apps -.-> crate__ikarita_reader_js__host
  crate__ikarita_reader_js__browser -.-> crate__ikarita_reader_js__host
  crate__ikarita_reader_js__host -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__host -.-> crate__ikarita_reader_js__scan
  classDef this stroke-width:3px
```
