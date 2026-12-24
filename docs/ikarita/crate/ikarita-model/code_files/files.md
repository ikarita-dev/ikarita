---
type: Part
title: "module ikarita-model::code_files::files"
description: "Holds the code files of one run of a reader, each parsed one time, and sends many files in each request."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::code_files`](../code_files.md) › module `ikarita-model::code_files::files`

# module `ikarita-model::code_files::files`

- Kind: module
- Code: [`crates/model/src/code_files/files.rs`](../../../../../crates/model/src/code_files/files.rs)

## What it does

> Holds the code files of one run of a reader, each parsed one time, and sends many files in each request. A file that stops the child costs only itself.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 09b3bdb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/model/src/code_files/files.rs:6`](../../../../../crates/model/src/code_files/files.rs#L6)
- [module `ikarita-model::parse_bound`](../parse_bound.md) · approximate · `use` line, path in the code · [`crates/model/src/code_files/files.rs:7`](../../../../../crates/model/src/code_files/files.rs#L7)
- [module `ikarita-model::runner`](../runner.md) · approximate · `use` line, path in the code · [`crates/model/src/code_files/files.rs:8`](../../../../../crates/model/src/code_files/files.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__code_Ufiles__files["module files"]:::this
  crate__ikarita_model__parse["module parse"]:::outside
  crate__ikarita_model__parse_Ubound["module parse_bound"]:::outside
  crate__ikarita_model__runner["module runner"]:::outside
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__parse
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__parse_Ubound
  crate__ikarita_model__code_Ufiles__files -.-> crate__ikarita_model__runner
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
