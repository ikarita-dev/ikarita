---
type: Part
title: "crate xtask"
description: "The tasks of the repository."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `xtask`

# crate `xtask`

- Kind: crate
- Output: binary
- Code: [`xtask/src/main.rs`](../../../xtask/src/main.rs)

## What it does

The `description` in `Cargo.toml`: The tasks of the repository.

The doc comment:

> The tasks of the repository (16a): `cargo xtask <task>`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](ikarita-core.md) · exact · Cargo dependency, and 2 relations of parts inside · [`xtask/Cargo.toml:12`](../../../xtask/Cargo.toml#L12)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, and 7 relations of parts inside · [`xtask/Cargo.toml:13`](../../../xtask/Cargo.toml#L13)
- [crate `ikarita-view`](ikarita-view.md) · exact · Cargo dependency, and 4 relations of parts inside · [`xtask/Cargo.toml:14`](../../../xtask/Cargo.toml#L14)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_view("crate ikarita-view · library")
  crate__xtask("crate xtask · binary"):::this
  crate__xtask --> crate__ikarita_core
  crate__xtask --> crate__ikarita_model
  crate__xtask --> crate__ikarita_view
  classDef this stroke-width:3px
```

## Inside

This part has 12 parts inside, 3 related parts outside and 34 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::ci`](xtask/ci.md) · The task `ci`: runs on this computer the steps of the jobs `lint` and `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at the first step that fails. · uses 7, used by 0
- [module `xtask::docs`](xtask/docs.md) · Writes the help of each command, from the program, into the page Commands of the Docs, so that nobody copies it by hand. · uses 3, used by 0

### Row 2

- [module `xtask::lines`](xtask/lines.md) · The task `lines`: the size of a file of the code (16a, D119). · uses 4, used by 1
- [module `xtask::mark`](xtask/mark.md) · The task `mark`: git never tracks a file named `Cargo.toml.orig` (16a, D161). · uses 3, used by 1
- [module `xtask::name`](xtask/name.md) · The task `name`: the name of the product is in one place (16a, D148). · uses 4, used by 1
- [module `xtask::view`](xtask/view.md) · The task `view` (16a, 16b): writes the view of a version and the pages of the service for the share service, or checks a written view. · uses 4, used by 1

### Row 3

- [module `xtask::error`](xtask/error.md) · The errors of the tasks. · uses 0, used by 10
- [module `xtask::exceptions`](xtask/exceptions.md) · The exceptions file of the line rule, `xtask/line-exceptions.toml` (16a, D119). · uses 1, used by 1
- [module `xtask::files`](xtask/files.md) · The files of the code: each regular file that git tracks with an extension of the code, except the files that 16a leaves out. · uses 2, used by 3
- [module `xtask::git`](xtask/git.md) · The environment of each git call of the tasks. · uses 0, used by 6
- [module `xtask::readme`](xtask/readme.md) · The task `readme` (16a, D159): `crates-io.md`, the page of the crate on crates.io, is `README.md` without its front matter. · uses 2, used by 1
- [module `xtask::site`](xtask/site.md) · The files of the site of the share service (D180, 14e "The pages of the service"): `cargo xtask view` writes them into `share-service/assets/site/` from the sources in `share-service/site/`. · uses 4, used by 1
