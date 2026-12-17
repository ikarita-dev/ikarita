---
type: Part
title: "module ikarita-reader-js::stack"
description: "The size of the stack on which the reader parses (19a): tree-sitter parses with a stack of its own, and the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::stack`

# module `ikarita-reader-js::stack`

- Kind: module
- Code: [`crates/reader-js/src/stack.rs`](../../../../crates/reader-js/src/stack.rs)

## What it does

> The size of the stack on which the reader parses (19a): tree-sitter
> parses with a stack of its own, and the reader walks a tree with a
> cursor, not by recursion; the large stack is a margin for the code of
> the libraries. The thread is `ikarita_model::on_large_stack`.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-js::child`](child.md) · approximate · `use` line · [`crates/reader-js/src/child.rs:15`](../../../../crates/reader-js/src/child.rs#L15)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__child["module child"]
  crate__ikarita_reader_js__stack["module stack"]:::this
  crate__ikarita_reader_js__child -.-> crate__ikarita_reader_js__stack
  classDef this stroke-width:3px
```
