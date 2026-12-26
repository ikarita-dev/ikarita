---
type: Part
title: "module ikarita-core::touched::files"
description: "Which changed files count for the reader of a pull request (D1043): not a test, not a document and not a manifest."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::touched`](../touched.md) › module `ikarita-core::touched::files`

# module `ikarita-core::touched::files`

- Kind: module
- Code: [`crates/core/src/touched/files.rs`](../../../../../crates/core/src/touched/files.rs)

## What it does

> Which changed files count for the reader of a pull request (D1043): not a test, not a document and not a manifest.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::touched::parts`](parts.md) · approximate · `use` line · [`crates/core/src/touched/parts.rs:7`](../../../../../crates/core/src/touched/parts.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__touched__files["module files"]:::this
  crate__ikarita_core__touched__parts["module parts"]
  crate__ikarita_core__touched__parts -.-> crate__ikarita_core__touched__files
  classDef this stroke-width:3px
```
