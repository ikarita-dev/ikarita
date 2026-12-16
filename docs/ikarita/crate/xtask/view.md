---
type: Part
title: "module xtask::view"
description: "The task `view` (16a, 16b): writes the view of a version and the pages of the service for the share service, or checks a written view."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `xtask`](../xtask.md) › module `xtask::view`

# module `xtask::view`

- Kind: module
- Code: [`xtask/src/view.rs`](../../../../xtask/src/view.rs)

## What it does

> The task `view` (16a, 16b): writes the view of a version and the pages
> of the service for the share service, or checks a written view.
>
> - `cargo xtask view <version> [--out <folder>]` writes `v/<version>/`
>   (the four files of the view) and `site/` (the pages, the style, the
>   script, the fonts and the pictures of the site, `site.rs`) under
>   `share-service/assets/`, or
>   under `<folder>` (the tests make their assets there, so that no test
>   writes into the repository). It refuses each version that is not the
>   version of this build: the view of an older version is never changed.
> - `cargo xtask view --check <version>` fails when the files of
>   `share-service/assets/v/<version>/` and of `share-service/assets/site/`
>   are not exactly the files and the bytes that the task writes: a
>   missing file, other bytes, or an extra file (the job `view` and the
>   job `prepare` of the release).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/view.rs:23`](../../../../xtask/src/view.rs#L23)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`xtask/src/view.rs:24`](../../../../xtask/src/view.rs#L24)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code · [`xtask/src/view.rs:26`](../../../../xtask/src/view.rs#L26)
- [module `xtask::site`](site.md) · approximate · `use` line · [`xtask/src/view.rs:27`](../../../../xtask/src/view.rs#L27)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__xtask__error["module error"]
  crate__xtask__site["module site"]
  crate__xtask__view["module view"]:::this
  crate__xtask__view -.-> crate__ikarita_model
  crate__xtask__view -.-> crate__ikarita_view
  crate__xtask__view -.-> crate__xtask__error
  crate__xtask__view -.-> crate__xtask__site
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
