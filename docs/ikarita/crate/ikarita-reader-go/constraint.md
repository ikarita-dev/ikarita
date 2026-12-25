---
type: Part
title: "module ikarita-reader-go::constraint"
description: "Says if Go builds a file for linux/amd64: from the end of its name, its line //go:build and its lines // +build, with the rules of the package go/build."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::constraint`

# module `ikarita-reader-go::constraint`

- Kind: module
- Code: [`crates/reader-go/src/constraint.rs`](../../../../crates/reader-go/src/constraint.rs)

## What it does

The description file:

> Says if Go builds a file for linux/amd64: from the end of its name, its line //go:build and its lines // +build, with the rules of the package go/build.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 3382b22.

The doc comment:

> The build constraints of a Go file for `linux/amd64` (05a, "When go
> cannot answer"): the name of the file, `//go:build` and `// +build`,
> as the package `go/build` reads them.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-go::from_files`](from_files.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:11`](../../../../crates/reader-go/src/from_files.rs#L11)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__constraint["module constraint"]:::this
  crate__ikarita_reader_go__from_Ufiles["module from_files"]
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__constraint
  classDef this stroke-width:3px
```
