---
type: Part
title: "module ikarita-model::folder_part"
description: "The folders that the running app needs and that are not code (28a): a content folder that the code reads and a static folder that a website serves, with the read of a path that gives them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::folder_part`

# module `ikarita-model::folder_part`

- Kind: module
- Code: [`crates/model/src/folder_part.rs`](../../../../crates/model/src/folder_part.rs)

## What it does

> The folders that the running app needs and that are not code (28a): a content folder that the code reads and a static folder that a website serves, with the read of a path that gives them.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::kind`](kind.md) · approximate · `use` line, path in the code · [`crates/model/src/folder_part.rs:3`](../../../../crates/model/src/folder_part.rs#L3)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/folder_part.rs:4`](../../../../crates/model/src/folder_part.rs#L4)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line · [`crates/model/src/folder_part.rs:5`](../../../../crates/model/src/folder_part.rs#L5)
- [module `ikarita-model::values`](values.md) · approximate · `use` line, path in the code · [`crates/model/src/folder_part.rs:6`](../../../../crates/model/src/folder_part.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line · [`crates/model/src/boundary.rs:19`](../../../../crates/model/src/boundary.rs#L19)
- [module `ikarita-model::folder_call`](folder_call.md) · approximate · `use` line · [`crates/model/src/folder_call.rs:9`](../../../../crates/model/src/folder_call.rs#L9)
- [module `ikarita-model::page_files`](page_files.md) · approximate · `use` line · [`crates/model/src/page_files.rs:5`](../../../../crates/model/src/page_files.rs#L5)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__boundary["module boundary"]
  crate__ikarita_model__folder_Ucall["module folder_call"]
  crate__ikarita_model__folder_Upart["module folder_part"]:::this
  crate__ikarita_model__kind["module kind"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__page_Ufiles["module page_files"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__boundary -.-> crate__ikarita_model__folder_Upart
  crate__ikarita_model__folder_Ucall -.-> crate__ikarita_model__folder_Upart
  crate__ikarita_model__folder_Upart -.-> crate__ikarita_model__kind
  crate__ikarita_model__folder_Upart -.-> crate__ikarita_model__map
  crate__ikarita_model__folder_Upart -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__folder_Upart -.-> crate__ikarita_model__values
  crate__ikarita_model__page_Ufiles -.-> crate__ikarita_model__folder_Upart
  classDef this stroke-width:3px
```
