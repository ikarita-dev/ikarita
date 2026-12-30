---
type: Part
title: "module ikarita-reader-python::request::reach::unread"
description: "The queries whose text the code does not say (33k): `conn.execute(text)` with a text that only the running program knows."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::reach`](../reach.md) › module `ikarita-reader-python::request::reach::unread`

# module `ikarita-reader-python::request::reach::unread`

- Kind: module
- Code: [`crates/reader-python/src/request/reach/unread.rs`](../../../../../../crates/reader-python/src/request/reach/unread.rs)

## What it does

> The queries whose text the code does not say (33k): `conn.execute(text)`
> with a text that only the running program knows. The card of the address
> says how many there are, so that no table is missing in silence.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/unread.rs:7`](../../../../../../crates/reader-python/src/request/reach/unread.rs#L7)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/unread.rs:9`](../../../../../../crates/reader-python/src/request/reach/unread.rs#L9)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/unread.rs:10`](../../../../../../crates/reader-python/src/request/reach/unread.rs#L10)
- [module `ikarita-reader-python::request::reach::said`](said.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/unread.rs:12`](../../../../../../crates/reader-python/src/request/reach/unread.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::request::reach::orm`](orm.md) · approximate · `use` line · [`crates/reader-python/src/request/reach/orm.rs:11`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__reach__orm["module orm"]
  crate__ikarita_reader_python__request__reach__said["module said"]
  crate__ikarita_reader_python__request__reach__unread["module unread"]:::this
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__reach__unread
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__reach__said
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
