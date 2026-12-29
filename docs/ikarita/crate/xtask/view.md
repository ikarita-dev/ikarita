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
>   (the six files of the view) and `site/` (the pages, the style, the
>   script, the fonts and the pictures of the site, `site.rs`) under
>   `share-service/assets/`, or
>   under `<folder>` (the tests make their assets there, so that no test
>   writes into the repository). It refuses each version that is not the
>   version of this build: the view of an older version is never changed.
> - `cargo xtask view --check <version>` fails when the files of
>   `share-service/assets/v/<version>/` and of `share-service/assets/site/`
>   are not exactly the files and the bytes that the task writes: a
>   missing file, other bytes, or an extra file (the job `view` and the
>   job `prepare` of the release). With no version, it checks each folder of
>   `share-service/assets/v/` (`kept.rs`: the job `view` and `cargo xtask ci`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`xtask/src/view.rs:25`](../../../../xtask/src/view.rs#L25)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`xtask/src/view.rs:26`](../../../../xtask/src/view.rs#L26)
- [module `xtask::error`](error.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`xtask/src/view.rs:28`](../../../../xtask/src/view.rs#L28)
- [module `xtask::git`](git.md) · approximate · 1 relation of a part inside · [`xtask/src/view/kept.rs:18`](../../../../xtask/src/view/kept.rs#L18)
- [module `xtask::site`](site.md) · approximate · `use` line · [`xtask/src/view.rs:29`](../../../../xtask/src/view.rs#L29)

Indirect: 1 more part, through the parts above.

## Used by

- [module `xtask::ci`](ci.md) · approximate · `use` line · [`xtask/src/ci.rs:21`](../../../../xtask/src/ci.rs#L21)
- [module `xtask::docs`](docs.md) · approximate · path in the code · [`xtask/src/docs.rs:84`](../../../../xtask/src/docs.rs#L84)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__xtask__ci["module ci"]
  crate__xtask__docs["module docs"]
  crate__xtask__error["module error"]
  crate__xtask__git["module git"]
  crate__xtask__site["module site"]
  crate__xtask__view["module view"]:::this
  crate__xtask__ci -.-> crate__xtask__view
  crate__xtask__docs -.-> crate__xtask__view
  crate__xtask__view -.-> crate__ikarita_model
  crate__xtask__view -.-> crate__ikarita_view
  crate__xtask__view -.-> crate__xtask__error
  crate__xtask__view -.-> crate__xtask__git
  crate__xtask__view -.-> crate__xtask__site
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__xtask__error["module error"]:::outside
  crate__xtask__git["module git"]:::outside
  subgraph crate__xtask__view ["module view"]
    crate__xtask__view__kept["module kept"]
  end
  crate__xtask__view__kept -.-> crate__xtask__error
  crate__xtask__view__kept -.-> crate__xtask__git
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::view::kept`](view/kept.md) · Says which views of the share service stay: each view of a version with a tag, unchanged, and the view of this build. · uses 2, used by 0
