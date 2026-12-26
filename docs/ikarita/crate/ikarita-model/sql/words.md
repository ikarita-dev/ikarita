---
type: Part
title: "module ikarita-model::sql::words"
description: "The words of an SQL text: the names with no quotes and no schema, and the signs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::words`

# module `ikarita-model::sql::words`

- Kind: module
- Code: [`crates/model/src/sql/words.rs`](../../../../../crates/model/src/sql/words.rs)

## What it does

> The words of an SQL text: the names with no quotes and no schema, and
> the signs. The texts in quotes and the comments give nothing.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line · [`crates/model/src/sql/schema.rs:7`](../../../../../crates/model/src/sql/schema.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__words["module words"]:::this
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__words
  classDef this stroke-width:3px
```
