---
type: Part
title: "module ikarita::settings::custom"
description: "The rules of the text of a custom template (23a, \"Custom\"; D353)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::settings`](../settings.md) › module `ikarita::settings::custom`

# module `ikarita::settings::custom`

- Kind: module
- Code: [`src/settings/custom.rs`](../../../../../src/settings/custom.rs)

## What it does

> The rules of the text of a custom template (23a, "Custom"; D353). The
> page checks the same rules while the person types (`template.js`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-reader-js`](../../ikarita-reader-js.md) · approximate · `use` line, path in the code · [`src/settings/custom.rs:4`](../../../../../src/settings/custom.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita__settings__custom["module custom"]:::this
  crate__ikarita__settings__custom -.-> crate__ikarita_reader_js
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
