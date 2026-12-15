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
>
> The files are in `files/` (16a, "The view"): `view.html` with one token
> at each place where the local page and the view of the share service
> differ, `ground.js`, and the style and the script in files of at most
> 350 lines, joined here in one fixed order at build time. This crate
> gives the local page of `open`: one file with everything inline (12a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line · [`crates/view/Cargo.toml:11`](../../../crates/view/Cargo.toml#L11)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 1 relation of a part inside · [`Cargo.toml:57`](../../../Cargo.toml#L57)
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
