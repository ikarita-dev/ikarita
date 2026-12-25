---
type: Part
title: "module ikarita-reader-php::parse::eval"
description: "Gives the value of a PHP expression from its tree, with the constants and the properties that the class of the file declares."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../parse.md) › module `ikarita-reader-php::parse::eval`

# module `ikarita-reader-php::parse::eval`

- Kind: module
- Code: [`crates/reader-php/src/parse/eval.rs`](../../../../../crates/reader-php/src/parse/eval.rs)

## What it does

> Gives the value of a PHP expression from its tree, with the constants and the properties that the class of the file declares.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/chain.rs:6`](../../../../../crates/reader-php/src/parse/eval/chain.rs#L6)
- [module `ikarita-reader-php::parse::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/parse/eval.rs:5`](../../../../../crates/reader-php/src/parse/eval.rs#L5)
- [module `ikarita-reader-php::parse::path`](path.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/texts.rs:3`](../../../../../crates/reader-php/src/parse/eval/texts.rs#L3)
- [module `ikarita-reader-php::parse::value`](value.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/parse/eval.rs:6`](../../../../../crates/reader-php/src/parse/eval.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-php::parse::asks`](asks.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/asks/words.rs:7`](../../../../../crates/reader-php/src/parse/asks/words.rs#L7)
- [module `ikarita-reader-php::parse::members`](members.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/members.rs:4`](../../../../../crates/reader-php/src/parse/members.rs#L4)
- [module `ikarita-reader-php::parse::script`](script.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/parse/script.rs:5`](../../../../../crates/reader-php/src/parse/script.rs#L5)
- [module `ikarita-reader-php::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-php/src/parse/walk.rs:10`](../../../../../crates/reader-php/src/parse/walk.rs#L10)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__jobs["module jobs"]:::outside
  crate__ikarita_reader_php__parse__asks["module asks"]
  crate__ikarita_reader_php__parse__eval["module eval"]:::this
  crate__ikarita_reader_php__parse__members["module members"]
  crate__ikarita_reader_php__parse__names["module names"]
  crate__ikarita_reader_php__parse__path["module path"]
  crate__ikarita_reader_php__parse__script["module script"]
  crate__ikarita_reader_php__parse__value["module value"]
  crate__ikarita_reader_php__parse__walk["module walk"]
  crate__ikarita_reader_php__parse__asks -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__jobs
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__path
  crate__ikarita_reader_php__parse__eval -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__members -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__script -.-> crate__ikarita_reader_php__parse__eval
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__eval
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_php__jobs["module jobs"]:::outside
  crate__ikarita_reader_php__parse__path["module path"]:::outside
  crate__ikarita_reader_php__parse__value["module value"]:::outside
  subgraph crate__ikarita_reader_php__parse__eval ["module eval"]
    crate__ikarita_reader_php__parse__eval__chain["module chain"]
    crate__ikarita_reader_php__parse__eval__texts["module texts"]
  end
  crate__ikarita_reader_php__parse__eval__chain -.-> crate__ikarita_reader_php__jobs
  crate__ikarita_reader_php__parse__eval__chain -.-> crate__ikarita_reader_php__parse__value
  crate__ikarita_reader_php__parse__eval__texts -.-> crate__ikarita_reader_php__parse__path
  crate__ikarita_reader_php__parse__eval__texts -.-> crate__ikarita_reader_php__parse__value
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::eval::chain`](eval/chain.md) · Reads a chain of PHP calls, such as Route::prefix('x')->group(…), with no recursion over its length. · uses 2, used by 0
- [module `ikarita-reader-php::parse::eval::texts`](eval/texts.md) · Reads a PHP text with its joined parts and a path that starts at the folder of the file or of the app. · uses 2, used by 0
