---
type: Part
title: "module ikarita-model::check"
description: "The rules of the map data that a program can check on the data alone (02a, 02b, 02c): the order of each list, the fields that are never null or empty, the tree of parts, the relations and the form of each path and line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::check`

# module `ikarita-model::check`

- Kind: module
- Code: [`crates/model/src/check.rs`](../../../../crates/model/src/check.rs)

## What it does

> The rules of the map data that a program can check on the data alone
> (02a, 02b, 02c): the order of each list, the fields that are never
> null or empty, the tree of parts, the relations and the form of each
> path and line. The reader of the map data refuses data that breaks
> one of them.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::description`](description.md) · approximate · 1 relation of a part inside · [`crates/model/src/check/part.rs:7`](../../../../crates/model/src/check/part.rs#L7)
- [module `ikarita-model::map`](map.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:10`](../../../../crates/model/src/check.rs#L10)
- [module `ikarita-model::path`](path.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:11`](../../../../crates/model/src/check.rs#L11)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/check.rs:12`](../../../../crates/model/src/check.rs#L12)
- [module `ikarita-model::values`](values.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/check.rs:13`](../../../../crates/model/src/check.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-model::json`](json.md) · approximate · `use` line · [`crates/model/src/json.rs:16`](../../../../crates/model/src/json.rs#L16)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__check["module check"]:::this
  crate__ikarita_model__description["module description"]
  crate__ikarita_model__json["module json"]
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__path["module path"]
  crate__ikarita_model__stable_Uname["module stable_name"]
  crate__ikarita_model__values["module values"]
  crate__ikarita_model__check -.-> crate__ikarita_model__description
  crate__ikarita_model__check -.-> crate__ikarita_model__map
  crate__ikarita_model__check -.-> crate__ikarita_model__path
  crate__ikarita_model__check -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__check -.-> crate__ikarita_model__values
  crate__ikarita_model__json -.-> crate__ikarita_model__check
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model__description["module description"]:::outside
  crate__ikarita_model__map["module map"]:::outside
  crate__ikarita_model__path["module path"]:::outside
  crate__ikarita_model__stable_Uname["module stable_name"]:::outside
  crate__ikarita_model__values["module values"]:::outside
  subgraph crate__ikarita_model__check ["module check"]
    crate__ikarita_model__check__part["module part"]
  end
  crate__ikarita_model__check__part -.-> crate__ikarita_model__description
  crate__ikarita_model__check__part -.-> crate__ikarita_model__map
  crate__ikarita_model__check__part -.-> crate__ikarita_model__path
  crate__ikarita_model__check__part -.-> crate__ikarita_model__stable_Uname
  crate__ikarita_model__check__part -.-> crate__ikarita_model__values
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::check::part`](check/part.md) · The rules of one part of the map data (02a, 02b, 02c): its tree, its role, its description, its lists, its span and its files. · uses 5, used by 0
