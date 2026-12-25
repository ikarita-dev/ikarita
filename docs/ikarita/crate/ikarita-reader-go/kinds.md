---
type: Part
title: "module ikarita-reader-go::kinds"
description: "The kinds of the parts of the Go reader (02a, D204): the role and the word of each."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::kinds`

# module `ikarita-reader-go::kinds`

- Kind: module
- Code: [`crates/reader-go/src/kinds.rs`](../../../../crates/reader-go/src/kinds.rs)

## What it does

> The kinds of the parts of the Go reader (02a, D204): the role and the
> word of each. They have the form `cut`, so that a repository with Rust
> and Go shows the two apart (D215).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/kinds.rs:5`](../../../../crates/reader-go/src/kinds.rs#L5)

## Used by

- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:10`](../../../../crates/reader-go/src/package.rs#L10)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__kinds["module kinds"]:::this
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
