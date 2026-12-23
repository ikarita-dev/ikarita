---
type: Part
title: "module ikarita-reader-php::parse"
description: "Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::parse`

# module `ikarita-reader-php::parse`

- Kind: module
- Code: [`crates/reader-php/src/parse.rs`](../../../../crates/reader-php/src/parse.rs)

## What it does

> Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/child.rs:7`](../../../../crates/reader-php/src/child.rs#L7)
- [module `ikarita-reader-php::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/comments.rs:3`](../../../../crates/reader-php/src/comments.rs#L3)
- [module `ikarita-reader-php::describe`](describe.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:4`](../../../../crates/reader-php/src/describe.rs#L4)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line · [`crates/reader-php/src/lines.rs:10`](../../../../crates/reader-php/src/lines.rs#L10)
- [module `ikarita-reader-php::require`](require.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/require.rs:2`](../../../../crates/reader-php/src/require.rs#L2)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__child["module child"]
  crate__ikarita_reader_php__comments["module comments"]
  crate__ikarita_reader_php__describe["module describe"]
  crate__ikarita_reader_php__lines["module lines"]
  crate__ikarita_reader_php__parse["module parse"]:::this
  crate__ikarita_reader_php__require["module require"]
  crate__ikarita_reader_php__child -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__comments -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__describe -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__lines -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__require -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
```

## Inside

This part has 5 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_php__parse ["module parse"]
    crate__ikarita_reader_php__parse__doc["module doc"]
    crate__ikarita_reader_php__parse__errors["module errors"]
    crate__ikarita_reader_php__parse__names["module names"]
    crate__ikarita_reader_php__parse__path["module path"]
    crate__ikarita_reader_php__parse__walk["module walk"]
  end
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__doc
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__errors
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__names
  crate__ikarita_reader_php__parse__walk -.-> crate__ikarita_reader_php__parse__path
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::walk`](parse/walk.md) · Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-php::parse::doc`](parse/doc.md) · Decides if a PHPDoc block is a description, and gives its text: a block with only tags, a licence or the name of the class is none. · uses 0, used by 1
- [module `ikarita-reader-php::parse::errors`](parse/errors.md) · Says how much of a PHP file with a syntax error the map can still trust. · uses 0, used by 1
- [module `ikarita-reader-php::parse::names`](parse/names.md) · Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does. · uses 0, used by 1
- [module `ikarita-reader-php::parse::path`](parse/path.md) · Reads the path of a require line when its text is fixed, also with __DIR__, dirname and a constant of the file. · uses 0, used by 1
