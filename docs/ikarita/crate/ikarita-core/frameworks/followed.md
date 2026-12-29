---
type: Part
title: "module ikarita-core::frameworks::followed"
description: "Finds the frameworks that the map follows from a request to the tables in one repository, and what stays out for each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::frameworks`](../frameworks.md) › module `ikarita-core::frameworks::followed`

# module `ikarita-core::frameworks::followed`

- Kind: module
- Code: [`crates/core/src/frameworks/followed.rs`](../../../../../crates/core/src/frameworks/followed.rs)

## What it does

The description file:

> Finds the frameworks that the map follows from a request to the tables in one repository, and what stays out for each one. The first page of a map takes its lines about requests and tables from it.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 31c7852. The code changed after this text.

The doc comment:

> The frameworks that the map follows in one repository (39b): what the
> first page of the map says about their requests and tables.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/frameworks/followed.rs:6`](../../../../../crates/core/src/frameworks/followed.rs#L6)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/frameworks/followed.rs:8`](../../../../../crates/core/src/frameworks/followed.rs#L8)

## Used by

- [module `ikarita-core::not_looked_for`](../not_looked_for.md) · approximate · `use` line · [`crates/core/src/not_looked_for.rs:6`](../../../../../crates/core/src/not_looked_for.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__frameworks__followed["module followed"]:::this
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]:::outside
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__frameworks__followed -.-> crate__ikarita_model
  crate__ikarita_core__frameworks__followed -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__frameworks__followed
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
