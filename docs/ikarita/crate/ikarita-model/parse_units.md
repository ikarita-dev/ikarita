---
type: Part
title: "module ikarita-model::parse_units"
description: "The replies of many units of a reader (03e; D1100): through its channel, or with none from its server in this process, with the same code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::parse_units`

# module `ikarita-model::parse_units`

- Kind: module
- Code: [`crates/model/src/parse_units.rs`](../../../../crates/model/src/parse_units.rs)

## What it does

> The replies of many units of a reader (03e; D1100): through its channel,
> or with none from its server in this process, with the same code.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/model/src/parse_units.rs:6`](../../../../crates/model/src/parse_units.rs#L6)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line, path in the code · [`crates/model/src/parse_units.rs:7`](../../../../crates/model/src/parse_units.rs#L7)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-model::code_files`](code_files.md) · approximate · 1 relation of a part inside · [`crates/model/src/code_files/files.rs:7`](../../../../crates/model/src/code_files/files.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__code_Ufiles["module code_files"]
  crate__ikarita_model__parse["module parse"]
  crate__ikarita_model__parse_Uunits["module parse_units"]:::this
  crate__ikarita_model__runner["module runner"]
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__parse_Uunits
  crate__ikarita_model__parse_Uunits -.-> crate__ikarita_model__parse
  crate__ikarita_model__parse_Uunits -.-> crate__ikarita_model__runner
  classDef this stroke-width:3px
```
