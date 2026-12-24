---
type: Part
title: "module ikarita-reader-go::address"
description: "The addresses of one Go file (22a, D301 to D305): each string literal that is no import and no struct tag; the request calls (`Get`, `Post`, `NewRequest`, `Dial`, …) and the field `BaseURL` of a composite literal, with the head of their values through `+`, `fmt.Sprintf`, a call and the `const`, `var` and `:=` of the same function or file, at most 4 names."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::address`

# module `ikarita-reader-go::address`

- Kind: module
- Code: [`crates/reader-go/src/address.rs`](../../../../crates/reader-go/src/address.rs)

## What it does

> The addresses of one Go file (22a, D301 to D305): each string literal
> that is no import and no struct tag; the request calls (`Get`, `Post`,
> `NewRequest`, `Dial`, …) and the field `BaseURL` of a composite
> literal, with the head of their values through `+`, `fmt.Sprintf`, a
> call and the `const`, `var` and `:=` of the same function or file, at
> most 4 names. Only the host of an address is kept. A `_test.go` file is
> never read: the reader keeps only the files of a build.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/address.rs:11`](../../../../crates/reader-go/src/address.rs#L11)
- [module `ikarita-reader-go::literal`](literal.md) · approximate · `use` line · [`crates/reader-go/src/address.rs:14`](../../../../crates/reader-go/src/address.rs#L14)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/address.rs:15`](../../../../crates/reader-go/src/address.rs#L15)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::folders`](folders.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/path.rs:9`](../../../../crates/reader-go/src/folders/path.rs#L9)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:7`](../../../../crates/reader-go/src/parse.rs#L7)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__address["module address"]:::this
  crate__ikarita_reader_go__folders["module folders"]
  crate__ikarita_reader_go__literal["module literal"]
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__address -.-> crate__ikarita_model
  crate__ikarita_reader_go__address -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__address -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__folders -.-> crate__ikarita_reader_go__address
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
