---
type: Part
title: "module ikarita-model::tokens"
description: "Counts the tokens of a code file before its parse, so that the readers of JavaScript, Ruby and PHP refuse a file that would take too much time or memory."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::tokens`

# module `ikarita-model::tokens`

- Kind: module
- Code: [`crates/model/src/tokens.rs`](../../../../crates/model/src/tokens.rs)

## What it does

The description file:

> Counts the tokens of a code file before its parse, so that the readers of JavaScript, Ruby and PHP refuse a file that would take too much time or memory.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 92004a0.

The doc comment:

> The count of the tokens of a code file before its parse (19a, 27a and
> 31a, "The limits"): a linear scan that never counts fewer than the leaves of the
> tree of tree-sitter, also with the missing leaves of a recovery from
> an error, as in the Go reader (05a).

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · 2 relations of parts inside · [`crates/reader-js/src/child.rs:17`](../../../../crates/reader-js/src/child.rs#L17)
- [crate `ikarita-reader-php`](../ikarita-reader-php.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/comments.rs:1`](../../../../crates/reader-php/src/comments.rs#L1)
- [crate `ikarita-reader-python`](../ikarita-reader-python.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/comments.rs:1`](../../../../crates/reader-python/src/comments.rs#L1)
- [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) · approximate · 2 relations of parts inside · [`crates/reader-ruby/src/child.rs:13`](../../../../crates/reader-ruby/src/child.rs#L13)
- [module `ikarita-model::code_files`](code_files.md) · approximate · `use` line, path in the code · [`crates/model/src/code_files.rs:10`](../../../../crates/model/src/code_files.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_python("crate ikarita-reader-python · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  crate__ikarita_model__code_Ufiles["module code_files"]
  crate__ikarita_model__tokens["module tokens"]:::this
  crate__ikarita_reader_js -.-> crate__ikarita_model__tokens
  crate__ikarita_reader_php -.-> crate__ikarita_model__tokens
  crate__ikarita_reader_python -.-> crate__ikarita_model__tokens
  crate__ikarita_reader_ruby -.-> crate__ikarita_model__tokens
  crate__ikarita_model__code_Ufiles -.-> crate__ikarita_model__tokens
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
