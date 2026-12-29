---
type: Part
title: "module ikarita-core::frameworks"
description: "Has the table of what the map gives for each framework, with the example repositories that prove it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::frameworks`

# module `ikarita-core::frameworks`

- Kind: module
- Code: [`crates/core/src/frameworks.rs`](../../../../crates/core/src/frameworks.rs)

## What it does

The description file:

> Has the table of what the map gives for each framework, with the example repositories that prove it. The site shows it, so a person knows before the install what the map has for their app.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 31c7852. The code changed after this text.

The doc comment:

> What the map has for each framework (39b): the table of the site, which a
> test compares with the map of an example repository of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/core/src/frameworks/followed.rs:6`](../../../../crates/core/src/frameworks/followed.rs#L6)
- [module `ikarita-core::run`](run.md) · approximate · 1 relation of a part inside · [`crates/core/src/frameworks/followed.rs:8`](../../../../crates/core/src/frameworks/followed.rs#L8)

Indirect: 31 more parts, through the parts above.

## Used by

- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/not_looked_for.rs:6`](../../../../crates/core/src/not_looked_for.rs#L6)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__frameworks["module frameworks"]:::this
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__frameworks -.-> crate__ikarita_model
  crate__ikarita_core__frameworks -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__frameworks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  subgraph crate__ikarita_core__frameworks ["module frameworks"]
    crate__ikarita_core__frameworks__followed["module followed"]
  end
  crate__ikarita_core__frameworks__followed -.-> crate__ikarita_model
  crate__ikarita_core__frameworks__followed -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__frameworks__followed
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::frameworks::followed`](frameworks/followed.md) · Finds the frameworks that the map follows from a request to the tables in one repository, and what stays out for each one. · uses 2, used by 1
