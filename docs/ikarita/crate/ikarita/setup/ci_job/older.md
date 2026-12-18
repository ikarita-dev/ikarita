---
type: Part
title: "module ikarita::setup::ci_job::older"
description: "The older text of the CI job file (D343): the text that each version of the tool from 0.1.0-alpha.2 to 0.1.0-alpha.8 wrote."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::setup`](../../setup.md) › [module `ikarita::setup::ci_job`](../ci_job.md) › module `ikarita::setup::ci_job::older`

# module `ikarita::setup::ci_job::older`

- Kind: module
- Code: [`src/setup/ci_job/older.rs`](../../../../../../src/setup/ci_job/older.rs)

## What it does

> The older text of the CI job file (D343): the text that each version
> of the tool from 0.1.0-alpha.2 to 0.1.0-alpha.8 wrote. At a raise of
> the version, a file that is exactly this text, with any version and
> any `go.mod`, becomes the text of the tool. A file that the person
> changed keeps its text; only its line of the version changes.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/setup/ci_job/older.rs:7`](../../../../../../src/setup/ci_job/older.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__setup__ci_Ujob__older["module older"]:::this
  crate__ikarita__setup__ci_Ujob__older -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
