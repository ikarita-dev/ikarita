---
type: Part
title: "crate ikarita-view"
description: "The view: the HTML, the style and the script of the interactive page, without data."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-view`

# crate `ikarita-view`

- Kind: crate
- Output: library
- Code: [`crates/view/src/lib.rs`](../../../crates/view/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The view: the HTML, the style and the script of the interactive page, without data.

The doc comment:

> The view: the HTML, the style and the script of the interactive page, without data.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency · [`crates/view/Cargo.toml:11`](../../../crates/view/Cargo.toml#L11)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:57`](../../../Cargo.toml#L57)
- [crate `xtask`](xtask.md) · exact · Cargo dependency · [`xtask/Cargo.toml:13`](../../../xtask/Cargo.toml#L13)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_view("crate ikarita-view · library"):::this
  crate__xtask("crate xtask · binary")
  crate__ikarita --> crate__ikarita_view
  crate__ikarita_view --> crate__ikarita_model
  crate__xtask --> crate__ikarita_view
  classDef this stroke-width:3px
```
