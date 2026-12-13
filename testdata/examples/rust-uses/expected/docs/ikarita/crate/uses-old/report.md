---
type: Part
title: "module uses-old::report"
description: "The report."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-old`](../uses-old.md) › module `uses-old::report`

# module `uses-old::report`

- Kind: module
- Code: [`crates/uses-old/src/report.rs`](../../../../crates/uses-old/src/report.rs)

## What it does

> The report.

## Entry points and pages

None.

## Uses

- [crate `uses-core`](../uses-core.md) · approximate · 1 relation of a part inside · [`crates/uses-old/src/report.rs:3`](../../../../crates/uses-old/src/report.rs#L3)
- [module `uses-old::summary`](summary.md) · approximate · `use` line, path in the code · [`crates/uses-old/src/report.rs:4`](../../../../crates/uses-old/src/report.rs#L4)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library"):::outside
  crate__uses_old__report["module report"]:::this
  crate__uses_old__summary["module summary"]
  crate__uses_old__report -.-> crate__uses_core
  crate__uses_old__report -.-> crate__uses_old__summary
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
