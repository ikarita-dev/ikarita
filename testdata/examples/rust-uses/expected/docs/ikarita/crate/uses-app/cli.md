---
type: Part
title: "module uses-app::cli"
description: "The command line, which names the library of its own crate."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-app`](../uses-app.md) › module `uses-app::cli`

# module `uses-app::cli`

- Kind: module
- Code: [`crates/uses-app/src/cli.rs`](../../../../crates/uses-app/src/cli.rs)

## What it does

> The command line, which names the library of its own crate.

## Entry points and pages

None.

## Uses

- [module `uses-app::model`](model.md) · approximate · `use` line · [`crates/uses-app/src/cli.rs:3`](../../../../crates/uses-app/src/cli.rs#L3)

## Used by

- [binary `crates/uses-app/src/main.rs`](binary-uses-app.md) · approximate · path in the code · [`crates/uses-app/src/main.rs:6`](../../../../crates/uses-app/src/main.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__uses_app__binary_uses_app["binary uses-app"]
  crate__uses_app__cli["module cli"]:::this
  crate__uses_app__model["module model"]
  crate__uses_app__binary_uses_app -.-> crate__uses_app__cli
  crate__uses_app__cli -.-> crate__uses_app__model
  classDef this stroke-width:3px
```
