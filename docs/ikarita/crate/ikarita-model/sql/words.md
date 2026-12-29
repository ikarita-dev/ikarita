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

- [module `ikarita-model::sql::columns`](columns.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/columns.rs:7`](../../../../../crates/model/src/sql/columns.rs#L7)
- [module `ikarita-model::sql::in_text`](in_text.md) · approximate · `use` line · [`crates/model/src/sql/in_text.rs:6`](../../../../../crates/model/src/sql/in_text.rs#L6)
- [module `ikarita-model::sql::keys`](keys.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/keys.rs:6`](../../../../../crates/model/src/sql/keys.rs#L6)
- [module `ikarita-model::sql::missing`](missing.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/missing.rs:7`](../../../../../crates/model/src/sql/missing.rs#L7)
- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:9`](../../../../../crates/model/src/sql/schema.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__columns["module columns"]
  crate__ikarita_model__sql__in_Utext["module in_text"]
  crate__ikarita_model__sql__keys["module keys"]
  crate__ikarita_model__sql__missing["module missing"]
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__words["module words"]:::this
  crate__ikarita_model__sql__columns -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__missing -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__words
  classDef this stroke-width:3px
```
