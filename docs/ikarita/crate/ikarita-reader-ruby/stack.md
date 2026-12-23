---
type: Part
title: "module ikarita-reader-ruby::stack"
description: "The size of the stack on which the reader parses (19a, 27a): tree-sitter parses with a stack of its own, and the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::stack`

# module `ikarita-reader-ruby::stack`

- Kind: module
- Code: [`crates/reader-ruby/src/stack.rs`](../../../../crates/reader-ruby/src/stack.rs)

## What it does

> The size of the stack on which the reader parses (19a, 27a): tree-sitter
> parses with a stack of its own, and the reader walks a tree with a
> cursor, not by recursion; the large stack is a margin for the code of
> the libraries. The thread is `ikarita_model::on_large_stack`.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line · [`crates/reader-ruby/src/child.rs:17`](../../../../crates/reader-ruby/src/child.rs#L17)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__child["module child"]
  crate__ikarita_reader_ruby__stack["module stack"]:::this
  crate__ikarita_reader_ruby__child -.-> crate__ikarita_reader_ruby__stack
  classDef this stroke-width:3px
```
