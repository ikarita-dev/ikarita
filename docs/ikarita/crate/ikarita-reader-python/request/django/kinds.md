---
type: Part
title: "module ikarita-reader-python::request::django::kinds"
description: "Says what a value of the code is for Django: a row, a set of rows, a model, an object or the request."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::kinds`

# module `ikarita-reader-python::request::django::kinds`

- Kind: module
- Code: [`crates/reader-python/src/request/django/kinds.rs`](../../../../../../crates/reader-python/src/request/django/kinds.rs)

## What it does

The description file:

> Says what a value of the code is for Django: a row, a set of rows, a model, an object or the request.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> What an expression is for Django (33m): a row, a set of rows, a class of a
> model, an object of a class, or a request.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/django/kinds.rs:8`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L8)
- [module `ikarita-reader-python::request::django::classes`](classes.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/django/kinds.rs:10`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L10)
- [module `ikarita-reader-python::request::django::models`](models.md) · approximate · `use` line · [`crates/reader-python/src/request/django/kinds.rs:11`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L11)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/django/kinds.rs:9`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::django::forms`](forms.md) · approximate · `use` line · [`crates/reader-python/src/request/django/forms.rs:8`](../../../../../../crates/reader-python/src/request/django/forms.rs#L8)
- [module `ikarita-reader-python::request::django::signals`](signals.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/signals.rs:6`](../../../../../../crates/reader-python/src/request/django/signals.rs#L6)
- [module `ikarita-reader-python::request::django::uses`](uses.md) · approximate · `use` line, path in the code, and 8 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:12`](../../../../../../crates/reader-python/src/request/django/uses.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]
  crate__ikarita_reader_python__request__django__forms["module forms"]
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::this
  crate__ikarita_reader_python__request__django__models["module models"]
  crate__ikarita_reader_python__request__django__signals["module signals"]
  crate__ikarita_reader_python__request__django__uses["module uses"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__django__models
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__signals -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses -.-> crate__ikarita_reader_python__request__django__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 3 related parts outside and 15 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__django__kinds ["module kinds"]
    crate__ikarita_reader_python__request__django__kinds__calls["module calls"]
    crate__ikarita_reader_python__request__django__kinds__fields["module fields"]
    crate__ikarita_reader_python__request__django__kinds__given["module given"]
    crate__ikarita_reader_python__request__django__kinds__views["module views"]
    crate__ikarita_reader_python__request__django__kinds__written["module written"]
  end
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__kinds__given -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__given -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__given -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__kinds__written -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__written -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__written -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::django::kinds::calls`](kinds/calls.md) · Says what a call gives in a Django app, and which function of the repository it runs. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::kinds::fields`](kinds/fields.md) · Says what a field of a value is in a Django app: a relation of a row, a manager, or a value that a class has. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::kinds::given`](kinds/given.md) · Gives a parameter with no written type the type of its calls, when all calls agree. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::kinds::views`](kinds/views.md) · The values that Django puts in a view, in a form and in a serializer: `self.object`, `self.get_queryset()`, the `serializer` of `perform_create`. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::kinds::written`](kinds/written.md) · The kind that a type of the code says: `QuerySet[Check]`, `type[Check]`. · uses 3, used by 0
