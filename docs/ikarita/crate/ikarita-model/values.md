---
type: Part
title: "module ikarita-model::values"
description: "The closed lists of machine values of the model: roles, outputs, interface types, the names of the facts of a data store, the facts of the relation \"uses\" (02a, 02b), and the values of the reader boundary (03a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::values`

# module `ikarita-model::values`

- Kind: module
- Code: [`crates/model/src/values.rs`](../../../../crates/model/src/values.rs)

## What it does

> The closed lists of machine values of the model: roles, outputs,
> interface types, the names of the facts of a data store, the facts of
> the relation "uses" (02a, 02b), and the values of the reader boundary
> (03a). The order of each list is the order of its table in the spec,
> and the derived `Ord` follows it.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-model::boundary`](boundary.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/model/src/boundary.rs:31`](../../../../crates/model/src/boundary.rs#L31)
- [module `ikarita-model::catalog`](catalog.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/catalog.rs:11`](../../../../crates/model/src/catalog.rs#L11)
- [module `ikarita-model::check`](check.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/model/src/check.rs:13`](../../../../crates/model/src/check.rs#L13)
- [module `ikarita-model::folder_part`](folder_part.md) · approximate · `use` line, path in the code · [`crates/model/src/folder_part.rs:6`](../../../../crates/model/src/folder_part.rs#L6)
- [module `ikarita-model::kind`](kind.md) · approximate · `use` line, path in the code · [`crates/model/src/kind.rs:11`](../../../../crates/model/src/kind.rs#L11)
- [module `ikarita-model::map`](map.md) · approximate · `use` line, path in the code · [`crates/model/src/map.rs:13`](../../../../crates/model/src/map.rs#L13)
- [module `ikarita-model::package`](package.md) · approximate · `use` line · [`crates/model/src/package.rs:8`](../../../../crates/model/src/package.rs#L8)
- [module `ikarita-model::pattern`](pattern.md) · approximate · `use` line · [`crates/model/src/pattern.rs:8`](../../../../crates/model/src/pattern.rs#L8)
- [module `ikarita-model::runner`](runner.md) · approximate · `use` line · [`crates/model/src/runner.rs:8`](../../../../crates/model/src/runner.rs#L8)
- [module `ikarita-model::stable_name`](stable_name.md) · approximate · `use` line, path in the code · [`crates/model/src/stable_name.rs:10`](../../../../crates/model/src/stable_name.rs#L10)

Indirect: 18 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_model__values ["module values"]
    crate__ikarita_model__values__fact_Ukind["module fact_kind"]
    crate__ikarita_model__values__station["module station"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::values::fact_kind`](values/fact_kind.md) · The rules of the facts of a relation (02b): which are exact, which have a name, which only read, and which are a dependency of a manifest. · uses 0, used by 0
- [module `ikarita-model::values::station`](values/station.md) · The stations of a request: the way in, the code that answers, the data, the pages and the files for the browser. · uses 0, used by 0
