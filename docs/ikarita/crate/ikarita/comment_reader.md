---
type: Part
title: "module ikarita::comment_reader"
description: "The comments of the files of a tree for the hash of the code (29a, D595): asks the reader of each language, in its parse child when the tool has one (03e), as for the parse of the map."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::comment_reader`

# module `ikarita::comment_reader`

- Kind: module
- Code: [`src/comment_reader.rs`](../../../../src/comment_reader.rs)

## What it does

> The comments of the files of a tree for the hash of the code (29a, D595): asks the reader of each language, in its parse child when the tool has one (03e), as for the parse of the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/comment_reader.rs:5`](../../../../src/comment_reader.rs#L5)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/comment_reader.rs:6`](../../../../src/comment_reader.rs#L6)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/comment_reader.rs:8`](../../../../src/comment_reader.rs#L8)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/comment_reader.rs:57`](../../../../src/comment_reader.rs#L57)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/comment_reader.rs:36`](../../../../src/comment_reader.rs#L36)

## Used by

- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/description_file.rs:20`](../../../../src/description_file.rs#L20)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/addresses.rs:11`](../../../../src/history/addresses.rs#L11)
- [module `ikarita::parse_child`](parse_child.md) · approximate · `use` line · [`src/parse_child.rs:16`](../../../../src/parse_child.rs#L16)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__comment_Ureader["module comment_reader"]:::this
  crate__ikarita__description_Ufile["module description_file"]
  crate__ikarita__history["module history"]
  crate__ikarita__parse_Uchild["module parse_child"]
  crate__ikarita__readers["module readers"]
  crate__ikarita__comment_Ureader -.-> crate__ikarita_core
  crate__ikarita__comment_Ureader -.-> crate__ikarita_exec
  crate__ikarita__comment_Ureader -.-> crate__ikarita_model
  crate__ikarita__comment_Ureader -.-> crate__ikarita__parse_Uchild
  crate__ikarita__comment_Ureader -.-> crate__ikarita__readers
  crate__ikarita__description_Ufile -.-> crate__ikarita__comment_Ureader
  crate__ikarita__history -.-> crate__ikarita__comment_Ureader
  crate__ikarita__parse_Uchild -.-> crate__ikarita__comment_Ureader
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
