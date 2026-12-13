---
type: Part
title: "module ikarita-model::json"
description: "The JSON form of the map data, byte by byte (02c): the writer and the reader."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::json`

# module `ikarita-model::json`

- Kind: module
- Code: [`crates/model/src/json.rs`](../../../../crates/model/src/json.rs)

## What it does

> The JSON form of the map data, byte by byte (02c): the writer and the
> reader.
>
> The pretty form of `serde_json` (an indent of two spaces) is the
> form of 02c: one key or one item on each line, `[]` for an empty
> list, one space after `:`, LF at the end of each line, and only `"`,
> `\` and U+0000 to U+001F escaped, the short forms where they exist and
> else `\u00XX` with lowercase digits. The tests of this module hold
> each of these rules, so a new version of the library cannot change
> them without notice.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::check`](check.md) · approximate · `use` line · [`crates/model/src/json.rs:16`](../../../../crates/model/src/json.rs#L16)
- [module `ikarita-model::map`](map.md) · approximate · `use` line · [`crates/model/src/json.rs:17`](../../../../crates/model/src/json.rs#L17)

Indirect: 3 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__check["module check"]
  crate__ikarita_model__json["module json"]:::this
  crate__ikarita_model__map["module map"]
  crate__ikarita_model__json -.-> crate__ikarita_model__check
  crate__ikarita_model__json -.-> crate__ikarita_model__map
  classDef this stroke-width:3px
```
