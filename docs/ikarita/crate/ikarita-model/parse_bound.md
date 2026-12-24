---
type: Part
title: "module ikarita-model::parse_bound"
description: "Splits the files of a reader into requests to its parse child: at most 64 files and 250 000 bytes in each, so that a map of many small files is fast."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::parse_bound`

# module `ikarita-model::parse_bound`

- Kind: module
- Code: [`crates/model/src/parse_bound.rs`](../../../../crates/model/src/parse_bound.rs)

## What it does

The description file:

> Splits the files of a reader into requests to its parse child: at most 64 files and 250 000 bytes in each, so that a map of many small files is fast.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

The doc comment:

> The bound of one request of the reader to its parse child (03e;
> D490): the most files and the most bytes in it.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-model::code_files`](code_files.md) · approximate · 1 relation of a part inside · [`crates/model/src/code_files/files.rs:7`](../../../../crates/model/src/code_files/files.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__code_Ufiles["module code_files"]
  crate__ikarita_model__parse_Ubound["module parse_bound"]:::this
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__parse_Ubound
  classDef this stroke-width:3px
```
