---
type: Part
title: "module ikarita-reader-go::packages"
description: "The packages of the catalog that the Go packages import, and the environment variables that they read (21a): the facts that the core joins with the catalog."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::packages`

# module `ikarita-reader-go::packages`

- Kind: module
- Code: [`crates/reader-go/src/packages.rs`](../../../../crates/reader-go/src/packages.rs)

## What it does

> The packages of the catalog that the Go packages import, and the
> environment variables that they read (21a): the facts that the core
> joins with the catalog. A `go.mod` lists the modules of the tests and
> the indirect modules too, so only an import gives a fact.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/packages.rs:9`](../../../../crates/reader-go/src/packages.rs#L9)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line · [`crates/reader-go/src/packages.rs:13`](../../../../crates/reader-go/src/packages.rs#L13)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/packages.rs:14`](../../../../crates/reader-go/src/packages.rs#L14)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:148`](../../../../crates/reader-go/src/entries.rs#L148)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__packages["module packages"]:::this
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__packages
  crate__ikarita_reader_go__packages -.-> crate__ikarita_model
  crate__ikarita_reader_go__packages -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__packages -.-> crate__ikarita_reader_go__package
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
