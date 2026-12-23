---
type: Part
title: "module ikarita-reader-go::tokens"
description: "The count of the tokens of a Go file before its parse (05a, \"Rules for the whole reader\"): a linear scan that never counts fewer tokens than Go has, so that tree-sitter never gets a file of too many tokens."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::tokens`

# module `ikarita-reader-go::tokens`

- Kind: module
- Code: [`crates/reader-go/src/tokens.rs`](../../../../crates/reader-go/src/tokens.rs)

## What it does

> The count of the tokens of a Go file before its parse (05a, "Rules for
> the whole reader"): a linear scan that never counts fewer tokens than
> Go has, so that tree-sitter never gets a file of too many tokens.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-go::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/comments.rs:6`](../../../../crates/reader-go/src/comments.rs#L6)
- [module `ikarita-reader-go::package`](package.md) · approximate · path in the code · [`crates/reader-go/src/package.rs:45`](../../../../crates/reader-go/src/package.rs#L45)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/source.rs:15`](../../../../crates/reader-go/src/patterns/source.rs#L15)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__comments["module comments"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__tokens["module tokens"]:::this
  crate__ikarita_reader_go__comments -.-> crate__ikarita_reader_go__tokens
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__tokens
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__tokens
  classDef this stroke-width:3px
```
