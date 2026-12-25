---
type: Part
title: "module ikarita-reader-php::parse::asks"
description: "What each method does with its objects, in the order of the code: the calls, the relations and the rows, so that the map knows which tables an address reads and writes (35a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::asks`

# module `ikarita-reader-php::parse::asks`

- Kind: module
- Code: [`crates/reader-php/src/parse/asks.rs`](../../../../../crates/reader-php/src/parse/asks.rs)

## What it does

> What each method does with its objects, in the order of the code: the calls, the relations and the rows, so that the map knows which tables an address reads and writes (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::eval`](eval.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/asks/words.rs:7`](../../../../../crates/reader-php/src/parse/asks/words.rs#L7)
- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-php/src/parse/asks.rs:9`](../../../../../crates/reader-php/src/parse/asks.rs#L9)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks.rs:10`](../../../../../crates/reader-php/src/parse/asks.rs#L10)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::inside`](inside.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/inside.rs:8`](../../../../../crates/reader-php/src/parse/inside.rs#L8)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/walk.rs:16`](../../../../../crates/reader-php/src/parse/walk.rs#L16)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__asks["module asks"]:::this
  crate__ikarita_reader_php__parse__eval["module eval"]
  crate__ikarita_reader_php__parse__inside["module inside"]
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__asks -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__asks -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__asks -.-> crate__ikarita_reader_php__parse__members
  crate__ikarita_reader_php__parse__inside -.-> crate__ikarita_reader_php__parse__asks
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__asks
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__eval["module eval"]:::outside
  crate__ikarita_reader_php__parse__inside["module inside"]:::outside
  subgraph crate__ikarita_reader_php__parse__asks ["module asks"]
    crate__ikarita_reader_php__parse__asks__closures["module closures"]
    crate__ikarita_reader_php__parse__asks__joins["module joins"]
    crate__ikarita_reader_php__parse__asks__words["module words"]
  end
  crate__ikarita_reader_php__parse__asks__closures -.-> crate__ikarita_reader_php__parse__asks__joins
  crate__ikarita_reader_php__parse__asks__closures -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__asks__joins -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__asks__words -.-> crate__ikarita_reader_php__parse__asks__joins
  crate__ikarita_reader_php__parse__asks__words -.-> crate__ikarita_reader_php__parse__eval
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::asks::closures`](asks/closures.md) · What the closures of a call get: a row of a list, or the query of the object (35a). · uses 2, used by 0
- [module `ikarita-reader-php::parse::asks::words`](asks/words.md) · The fixed words of a call that name a table, a relation or a class; no other text of the code (35a). · uses 2, used by 0

### Row 2

- [module `ikarita-reader-php::parse::asks::joins`](asks/joins.md) · The tables that a call joins to a query, as a text or as another query, also when the code builds the list in a variable of the same function (35a). · uses 1, used by 2
