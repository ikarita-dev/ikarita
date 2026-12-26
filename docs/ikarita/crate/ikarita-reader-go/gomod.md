---
type: Part
title: "module ikarita-reader-go::gomod"
description: "Reads the module path, the Go version and the ignored folders of a go.mod when the go command cannot answer."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::gomod`

# module `ikarita-reader-go::gomod`

- Kind: module
- Code: [`crates/reader-go/src/gomod.rs`](../../../../crates/reader-go/src/gomod.rs)

## What it does

The description file:

> Reads the module path, the Go version and the ignored folders of a go.mod when the go command cannot answer. It gives nothing for a file that can be broken, so the error of go stays.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 3382b22. The code changed after this text.

The doc comment:

> The lines of a `go.mod` that the reader needs when `go` cannot answer
> (05a): the module path, the Go version and the ignored folders.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-go::from_files`](from_files.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:13`](../../../../crates/reader-go/src/from_files.rs#L13)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:14`](../../../../crates/reader-go/src/modules.rs#L14)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__from_Ufiles["module from_files"]
  crate__ikarita_reader_go__gomod["module gomod"]:::this
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__gomod
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__gomod
  classDef this stroke-width:3px
```
