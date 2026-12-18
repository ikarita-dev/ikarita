---
type: Part
title: "module ikarita-reader-go::env"
description: "The environment variables that a Go file reads with a fixed name (21a, \"VariableFact\"): `os.Getenv` and `os.LookupEnv` with a string literal, through the name of the import of `\"os\"`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::env`

# module `ikarita-reader-go::env`

- Kind: module
- Code: [`crates/reader-go/src/env.rs`](../../../../crates/reader-go/src/env.rs)

## What it does

> The environment variables that a Go file reads with a fixed name (21a,
> "VariableFact"): `os.Getenv` and `os.LookupEnv` with a string literal,
> through the name of the import of `"os"`. The name, never its value.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::literal`](literal.md) · approximate · `use` line · [`crates/reader-go/src/env.rs:7`](../../../../crates/reader-go/src/env.rs#L7)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/env.rs:8`](../../../../crates/reader-go/src/env.rs#L8)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · path in the code · [`crates/reader-go/src/env.rs:19`](../../../../crates/reader-go/src/env.rs#L19)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:9`](../../../../crates/reader-go/src/parse.rs#L9)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__env["module env"]:::this
  crate__ikarita_reader_go__literal["module literal"]
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__env -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__env -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__env -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__env
  classDef this stroke-width:3px
```
