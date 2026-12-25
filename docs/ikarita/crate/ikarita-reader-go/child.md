---
type: Part
title: "module ikarita-reader-go::child"
description: "The parse of the Go reader in its parse child (05a, \"The parse child\"; 03e; D156, D163)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::child`

# module `ikarita-reader-go::child`

- Kind: module
- Code: [`crates/reader-go/src/child.rs`](../../../../crates/reader-go/src/child.rs)

## What it does

> The parse of the Go reader in its parse child (05a, "The parse
> child"; 03e; D156, D163). One request is one Go package: its name and
> its built files, in their order. The reply holds what the reader takes
> from the files and the entry points of the patterns. The reader sends
> the requests to the parse child of the runner, or with no child serves
> them itself, with the same code. When a child stops on a package, the
> reader finds the files that stop it, one at a time, and reads the
> package again without them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:14`](../../../../crates/reader-go/src/child.rs#L14)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:18`](../../../../crates/reader-go/src/child.rs#L18)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:19`](../../../../crates/reader-go/src/child.rs#L19)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:20`](../../../../crates/reader-go/src/child.rs#L20)
- [module `ikarita-reader-go::stack`](stack.md) · approximate · `use` line · [`crates/reader-go/src/child.rs:21`](../../../../crates/reader-go/src/child.rs#L21)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:9`](../../../../crates/reader-go/src/package.rs#L9)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__child["module child"]:::this
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__stack["module stack"]
  crate__ikarita_reader_go__child -.-> crate__ikarita_model
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__stack
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__child
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
