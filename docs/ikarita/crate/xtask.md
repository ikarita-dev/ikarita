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

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, and 2 relations of parts inside · [`xtask/Cargo.toml:12`](../../../xtask/Cargo.toml#L12)
- [crate `ikarita-view`](ikarita-view.md) · exact · Cargo dependency · [`xtask/Cargo.toml:13`](../../../xtask/Cargo.toml#L13)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_view("crate ikarita-view · library")
  crate__xtask("crate xtask · binary"):::this
  crate__xtask --> crate__ikarita_model
  crate__xtask --> crate__ikarita_view
  classDef this stroke-width:3px
```

## Inside

This level has 8 parts inside, 1 related part outside and 19 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__xtask ["crate xtask · binary"]
    crate__xtask__ci["module ci"]
    crate__xtask__error["module error"]
    crate__xtask__exceptions["module exceptions"]
    crate__xtask__files["module files"]
    crate__xtask__git["module git"]
    crate__xtask__lines["module lines"]
    crate__xtask__name["module name"]
    crate__xtask__readme["module readme"]
  end
  crate__xtask__ci -.-> crate__ikarita_model
  crate__xtask__ci -.-> crate__xtask__error
  crate__xtask__ci -.-> crate__xtask__git
  crate__xtask__ci -.-> crate__xtask__lines
  crate__xtask__ci -.-> crate__xtask__name
  crate__xtask__ci -.-> crate__xtask__readme
  crate__xtask__exceptions -.-> crate__xtask__error
  crate__xtask__files -.-> crate__xtask__error
  crate__xtask__files -.-> crate__xtask__git
  crate__xtask__lines -.-> crate__xtask__error
  crate__xtask__lines -.-> crate__xtask__exceptions
  crate__xtask__lines -.-> crate__xtask__files
  crate__xtask__lines -.-> crate__xtask__git
  crate__xtask__name -.-> crate__ikarita_model
  crate__xtask__name -.-> crate__xtask__error
  crate__xtask__name -.-> crate__xtask__files
  crate__xtask__name -.-> crate__xtask__git
  crate__xtask__readme -.-> crate__xtask__error
  crate__xtask__readme -.-> crate__xtask__git
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `xtask::ci`](xtask/ci.md) · The task `ci`: runs on this computer the steps of the jobs `lint` and `test` of `.github/workflows/ci.yml` (16b), in their order, and stops at the first step that fails. · uses 6, used by 0

### Row 2

- [module `xtask::lines`](xtask/lines.md) · The task `lines`: the size of a file of the code (16a, D119). · uses 4, used by 1
- [module `xtask::name`](xtask/name.md) · The task `name`: the name of the product is in one place (16a, D148). · uses 4, used by 1

### Row 3

- [module `xtask::error`](xtask/error.md) · The errors of the tasks. · uses 0, used by 6
- [module `xtask::exceptions`](xtask/exceptions.md) · The exceptions file of the line rule, `xtask/line-exceptions.toml` (16a, D119). · uses 1, used by 1
- [module `xtask::files`](xtask/files.md) · The files of the code: each regular file that git tracks with an extension of the code, except the files that 16a leaves out. · uses 2, used by 2
- [module `xtask::git`](xtask/git.md) · The environment of each git call of the tasks. · uses 0, used by 5
- [module `xtask::readme`](xtask/readme.md) · The task `readme` (16a, D159): `crates-io.md`, the page of the crate on crates.io, is `README.md` without its front matter. · uses 2, used by 1
