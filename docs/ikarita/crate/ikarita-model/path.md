---
type: Part
title: "module ikarita-model::path"
description: "The form of a path in the model (02a, 02d, 03a): relative to the root of the repository, with `/` between the names, and never `.` or `..` as a name."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::path`

# module `ikarita-model::path`

- Kind: module
- Code: [`crates/model/src/path.rs`](../../../../crates/model/src/path.rs)

## What it does

> The form of a path in the model (02a, 02d, 03a): relative to the root
> of the repository, with `/` between the names, and never `.` or `..`
> as a name. A `\` is a byte of a name, as on the file systems of Linux
> and macOS, never a separator.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-model::check`](check.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:11`](../../../../crates/model/src/check.rs#L11)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · path in the code · [`crates/model/src/stable_name.rs:189`](../../../../crates/model/src/stable_name.rs#L189)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__check["module check"]
  crate__ikarita_model__path["module path"]:::this
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__check -.-> crate__ikarita_model__path
  crate__ikarita_model__stable_Uname -.-> crate__ikarita_model__path
  classDef this stroke-width:3px
```
