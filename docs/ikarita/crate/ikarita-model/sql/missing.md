---
type: Part
title: "module ikarita-model::sql::missing"
description: "Names the tables that a query uses and that nothing in the repository makes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::missing`

# module `ikarita-model::sql::missing`

- Kind: module
- Code: [`crates/model/src/sql/missing.rs`](../../../../../crates/model/src/sql/missing.rs)

## What it does

The description file:

> Names the tables that a query uses and that nothing in the repository makes. It gives no name when it is not sure, because a false line is worse than none.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 8fab62d.

The doc comment:

> The tables that a query names and that no `CREATE TABLE` of the repository
> makes (39d). A wrong name is worse than none: a name that this code is not
> sure of gives nothing.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::repo_path`](../repo_path.md) · approximate · `use` line · [`crates/model/src/sql/missing.rs:9`](../../../../../crates/model/src/sql/missing.rs#L9)
- [module `ikarita-model::sql::words`](words.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/missing.rs:7`](../../../../../crates/model/src/sql/missing.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__repo_Upath["module repo_path"]:::outside
  crate__ikarita_model__sql__missing["module missing"]:::this
  crate__ikarita_model__sql__words["module words"]
  crate__ikarita_model__sql__missing -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__sql__missing -.-> crate__ikarita_model__sql__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
