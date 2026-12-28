---
type: Part
title: "module ikarita-core::request::repository::lines"
description: "Joins many lines of a program into one line with a number, and keeps the lines between libraries for the cards and Impact."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::repository`](../repository.md) › module `ikarita-core::request::repository::lines`

# module `ikarita-core::request::repository::lines`

- Kind: module
- Code: [`crates/core/src/request/repository/lines.rs`](../../../../../../crates/core/src/request/repository/lines.rs)

## What it does

The description file:

> Joins many lines of a program into one line with a number, and keeps the lines between libraries for the cards and Impact.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit c5b8486. The code changed after this text.

The doc comment:

> The lines of the first picture (33j): from the programs to the libraries,
> and from both to the tables and the services. A program that uses many
> libraries of one folder has one line to the folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/repository/lines.rs:7`](../../../../../../crates/core/src/request/repository/lines.rs#L7)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/repository/lines.rs:12`](../../../../../../crates/core/src/request/repository/lines.rs#L12)
- [module `ikarita-core::request::changed`](../changed.md) · approximate · `use` line · [`crates/core/src/request/repository/lines.rs:13`](../../../../../../crates/core/src/request/repository/lines.rs#L13)
- [module `ikarita-core::request::repository::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/core/src/request/repository/lines.rs:9`](../../../../../../crates/core/src/request/repository/lines.rs#L9)
- [module `ikarita-core::request::repository::services`](services.md) · approximate · `use` line · [`crates/core/src/request/repository/lines.rs:11`](../../../../../../crates/core/src/request/repository/lines.rs#L11)

Indirect: 9 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::repository::items`](items.md) · approximate · `use` line · [`crates/core/src/request/repository/items.rs:10`](../../../../../../crates/core/src/request/repository/items.rs#L10)
- [module `ikarita-core::request::repository::services`](services.md) · approximate · `use` line · [`crates/core/src/request/repository/services.rs:11`](../../../../../../crates/core/src/request/repository/services.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__changed["module changed"]:::outside
  crate__ikarita_core__request__repository__apps["module apps"]
  crate__ikarita_core__request__repository__items["module items"]
  crate__ikarita_core__request__repository__lines["module lines"]:::this
  crate__ikarita_core__request__repository__services["module services"]
  crate__ikarita_core__request__repository__items -.-> crate__ikarita_core__request__repository__lines
  crate__ikarita_core__request__repository__lines -.-> crate__ikarita_model
  crate__ikarita_core__request__repository__lines -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__repository__lines -.-> crate__ikarita_core__request__changed
  crate__ikarita_core__request__repository__lines -.-> crate__ikarita_core__request__repository__apps
  crate__ikarita_core__request__repository__lines -.-> crate__ikarita_core__request__repository__services
  crate__ikarita_core__request__repository__services -.-> crate__ikarita_core__request__repository__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
