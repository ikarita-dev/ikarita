---
type: Part
title: "module ikarita-reader-php::request::schema"
description: "Where the migrations of a PHP app make each table (36b): Laravel (`Schema::create`), CakePHP and Phinx (`$this->table(…)->create()`), and the texts of SQL."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::schema`

# module `ikarita-reader-php::request::schema`

- Kind: module
- Code: [`crates/reader-php/src/request/schema.rs`](../../../../../crates/reader-php/src/request/schema.rs)

## What it does

> Where the migrations of a PHP app make each table (36b): Laravel
> (`Schema::create`), CakePHP and Phinx (`$this->table(…)->create()`), and
> the texts of SQL. The code never runs: a table whose name is not a fixed
> text has no place.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/request/schema.rs:9`](../../../../../crates/reader-php/src/request/schema.rs#L9)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line · [`crates/reader-php/src/request/schema.rs:15`](../../../../../crates/reader-php/src/request/schema.rs#L15)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/request/schema.rs:16`](../../../../../crates/reader-php/src/request/schema.rs#L16)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__request__schema["module schema"]:::this
  crate__ikarita_reader_php__request__schema -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__schema -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__request__schema -.-> crate__ikarita_reader_php__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_php__request__schema ["module schema"]
    crate__ikarita_reader_php__request__schema__tokens["module tokens"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::schema::tokens`](schema/tokens.md) · The words, the fixed texts and the signs of a migration. · uses 0, used by 0
