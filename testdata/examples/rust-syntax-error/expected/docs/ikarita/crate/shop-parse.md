---
type: Part
title: "crate shop-parse"
description: "Parses the orders of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shop-parse`

# crate `shop-parse`

- Kind: crate
- Output: library, binary
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

The `description` in `Cargo.toml`: Parses the orders of the shop.

The doc comment:

> The parser of the orders.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__shop_parse ["crate shop-parse · library, binary"]
    crate__shop_parse__binary_repair["binary repair"]
    crate__shop_parse__format["module format"]
    crate__shop_parse__lexer["module lexer"]
    crate__shop_parse__parser["module parser"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `src/bin/repair.rs`](shop-parse/binary-repair.md) · No description in the code. · uses 0, used by 0
- [module `shop-parse::format`](shop-parse/format.md) · Writes an order back as text. · uses 0, used by 0
- [module `shop-parse::lexer`](shop-parse/lexer.md) · No description in the code. · uses 0, used by 0
- [module `shop-parse::parser`](shop-parse/parser.md) · No description in the code. · uses 0, used by 0
