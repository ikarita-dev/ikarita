---
type: Part
title: "module ikarita-reader-go::stack"
description: "The size of the stack on which the Go reader parses and reads the Go files and runs the patterns (05a). tree-sitter parses with a stack of its own, and the code of the reader walks a tree with a cursor, not by recursion; the large stack is a margin for the code of the libraries."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::stack`

# module `ikarita-reader-go::stack`

- Kind: module
- Code: [`crates/reader-go/src/stack.rs`](../../../../crates/reader-go/src/stack.rs)

## What it does

> The size of the stack on which the Go reader parses and reads the Go
> files and runs the patterns (05a). tree-sitter parses with a stack of
> its own, and the code of the reader walks a tree with a cursor, not by
> recursion; the large stack is a margin for the code of the libraries.
> The thread is `ikarita_model::on_large_stack`.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-go::child`](child.md) · approximate · `use` line · [`crates/reader-go/src/child.rs:21`](../../../../crates/reader-go/src/child.rs#L21)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__child["module child"]
  crate__ikarita_reader_go__stack["module stack"]:::this
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__stack
  classDef this stroke-width:3px
```
