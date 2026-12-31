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

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/code.rs:9`](../../../../../crates/reader-python/src/request/code.rs#L9)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/request/code.rs:12`](../../../../../crates/reader-python/src/request/code.rs#L12)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/code/types.rs:105`](../../../../../crates/reader-python/src/request/code/types.rs#L105)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-python/src/request/code.rs:11`](../../../../../crates/reader-python/src/request/code.rs#L11)
- [module `ikarita-reader-python::resolve`](../resolve.md) · approximate · `use` line · [`crates/reader-python/src/request/code.rs:13`](../../../../../crates/reader-python/src/request/code.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::request::answers`](answers.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/answers.rs:6`](../../../../../crates/reader-python/src/request/answers.rs#L6)
- [module `ikarita-reader-python::request::django`](django.md) · approximate · `use` line, and 26 relations of parts inside · [`crates/reader-python/src/request/django.rs:10`](../../../../../crates/reader-python/src/request/django.rs#L10)
- [module `ikarita-reader-python::request::limits`](limits.md) · approximate · `use` line · [`crates/reader-python/src/request/limits.rs:9`](../../../../../crates/reader-python/src/request/limits.rs#L9)
- [module `ikarita-reader-python::request::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/request/names.rs:8`](../../../../../crates/reader-python/src/request/names.rs#L8)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/orm.rs:7`](../../../../../crates/reader-python/src/request/orm.rs#L7)
- [module `ikarita-reader-python::request::programs`](programs.md) · approximate · `use` line · [`crates/reader-python/src/request/programs.rs:5`](../../../../../crates/reader-python/src/request/programs.rs#L5)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-python/src/request/reach.rs:10`](../../../../../crates/reader-python/src/request/reach.rs#L10)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · `use` line · [`crates/reader-python/src/request/schema.rs:9`](../../../../../crates/reader-python/src/request/schema.rs#L9)
- [module `ikarita-reader-python::request::texts`](texts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/texts.rs:8`](../../../../../crates/reader-python/src/request/texts.rs#L8)
- [module `ikarita-reader-python::request::ways`](ways.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/ways.rs:8`](../../../../../crates/reader-python/src/request/ways.rs#L8)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 4 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__depends["module depends"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__code ["module code"]
    crate__ikarita_reader_python__request__code__fast["module fast"]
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

- [module `ikarita-reader-python::request::code::fast`](code/fast.md) · A map whose keys are places in the code. · uses 0, used by 0
- [module `ikarita-reader-python::request::code::items`](code/items.md) · The items of a list, of a dictionary and of their rows: `for name, run in STEPS`, `HANDLERS[kind]`. · uses 1, used by 0
- [module `ikarita-reader-python::request::code::member`](code/member.md) · The member of a value: `store.save`, `self.db.write`. · uses 1, used by 0
- [module `ikarita-reader-python::request::code::types`](code/types.md) · The class of an object, from a written type, a call or `__init__`. · uses 2, used by 0
