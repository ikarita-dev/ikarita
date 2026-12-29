---
type: Part
title: "module ikarita-reader-python::request::code"
description: "What a name of the code stands for (33k): a function, a class, an object of a class, or something of a library."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::code`

# module `ikarita-reader-python::request::code`

- Kind: module
- Code: [`crates/reader-python/src/request/code.rs`](../../../../../crates/reader-python/src/request/code.rs)

## What it does

> What a name of the code stands for (33k): a function, a class, an object
> of a class, or something of a library. It is the text that says it: the
> names of a function, an import, a written type and `__init__`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/request/code.rs:8`](../../../../../crates/reader-python/src/request/code.rs#L8)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/code/types.rs:105`](../../../../../crates/reader-python/src/request/code/types.rs#L105)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-python/src/request/code.rs:7`](../../../../../crates/reader-python/src/request/code.rs#L7)
- [module `ikarita-reader-python::resolve`](../resolve.md) · approximate · `use` line · [`crates/reader-python/src/request/code.rs:9`](../../../../../crates/reader-python/src/request/code.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::request::programs`](programs.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:5`](../../../../../crates/reader-python/src/request/programs.rs#L5)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-python/src/request/reach.rs:10`](../../../../../crates/reader-python/src/request/reach.rs#L10)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · `use` line · [`crates/reader-python/src/request/schema.rs:9`](../../../../../crates/reader-python/src/request/schema.rs#L9)
- [module `ikarita-reader-python::request::texts`](texts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/texts.rs:6`](../../../../../crates/reader-python/src/request/texts.rs#L6)
- [module `ikarita-reader-python::request::ways`](ways.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/ways.rs:6`](../../../../../crates/reader-python/src/request/ways.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__request__code["module code"]:::this
  crate__ikarita_reader_python__request__depends["module depends"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__programs["module programs"]
  crate__ikarita_reader_python__request__reach["module reach"]
  crate__ikarita_reader_python__request__schema["module schema"]
  crate__ikarita_reader_python__request__texts["module texts"]
  crate__ikarita_reader_python__request__ways["module ways"]
  crate__ikarita_reader_python__resolve["module resolve"]:::outside
  crate__ikarita_reader_python__request__code -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__request__code -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__code -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__code -.-> crate__ikarita_reader_python__resolve
  crate__ikarita_reader_python__request__programs -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__texts -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__ways -.-> crate__ikarita_reader_python__request__code
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__depends["module depends"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__code ["module code"]
    crate__ikarita_reader_python__request__code__items["module items"]
    crate__ikarita_reader_python__request__code__member["module member"]
    crate__ikarita_reader_python__request__code__types["module types"]
  end
  crate__ikarita_reader_python__request__code__items -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__code__member -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__code__types -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__code__types -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::code::items`](code/items.md) · The items of a list, of a dictionary and of their rows: `for name, run in STEPS`, `HANDLERS[kind]`. · uses 1, used by 0
- [module `ikarita-reader-python::request::code::member`](code/member.md) · The member of a value: `store.save`, `self.db.write`. · uses 1, used by 0
- [module `ikarita-reader-python::request::code::types`](code/types.md) · The class of an object, from a written type, a call or `__init__`. · uses 2, used by 0
