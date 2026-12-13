---
type: Part
title: "module ikarita-reader-go::package"
description: "The parts of the Go reader (05a, \"Go modules\", \"Go packages\", \"The files of each part\", \"A file that does not parse\"; 05b, \"Descriptions\" and \"Tags\")."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::package`

# module `ikarita-reader-go::package`

- Kind: module
- Code: [`crates/reader-go/src/package.rs`](../../../../crates/reader-go/src/package.rs)

## What it does

> The parts of the Go reader (05a, "Go modules", "Go packages", "The
> files of each part", "A file that does not parse"; 05b,
> "Descriptions" and "Tags").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/package.rs:7`](../../../../crates/reader-go/src/package.rs#L7)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:9`](../../../../crates/reader-go/src/package.rs#L9)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:10`](../../../../crates/reader-go/src/package.rs#L10)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/package.rs:11`](../../../../crates/reader-go/src/package.rs#L11)
- [module `ikarita-reader-go::tags`](tags.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:12`](../../../../crates/reader-go/src/package.rs#L12)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line · [`crates/reader-go/src/entries.rs:11`](../../../../crates/reader-go/src/entries.rs#L11)
- [module `ikarita-reader-go::relations`](relations.md) · approximate · `use` line · [`crates/reader-go/src/relations.rs:9`](../../../../crates/reader-go/src/relations.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__package["module package"]:::this
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__relations["module relations"]
  crate__ikarita_reader_go__tags["module tags"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__package -.-> crate__ikarita_model
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__tags
  crate__ikarita_reader_go__relations -.-> crate__ikarita_reader_go__package
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
