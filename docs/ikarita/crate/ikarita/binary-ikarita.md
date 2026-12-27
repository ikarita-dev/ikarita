---
type: Part
title: "binary src/main.rs"
description: "The binary: it gives the run of the tool the values of the process."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › binary `src/main.rs`

# binary `src/main.rs`

- Kind: binary
- Code: [`src/main.rs`](../../../../src/main.rs)

## What it does

> The binary: it gives the run of the tool the values of the process.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · path in the code · [`src/main.rs:10`](../../../../src/main.rs#L10)
- [module `ikarita::cli`](cli.md) · approximate · path in the code · [`src/main.rs:28`](../../../../src/main.rs#L28)
- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/main.rs:20`](../../../../src/main.rs#L20)
- [module `ikarita::defects`](defects.md) · approximate · path in the code · [`src/main.rs:21`](../../../../src/main.rs#L21)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/main.rs:13`](../../../../src/main.rs#L13)

Indirect: 47 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__binary_ikarita["binary ikarita"]:::this
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita__cli["module cli"]
  crate__ikarita__commands["module commands"]
  crate__ikarita__defects["module defects"]
  crate__ikarita__parse_Uchild["module parse_child"]
  crate__ikarita__binary_ikarita -.-> crate__ikarita_exec
  crate__ikarita__binary_ikarita -.-> crate__ikarita__cli
  crate__ikarita__binary_ikarita -.-> crate__ikarita__commands
  crate__ikarita__binary_ikarita -.-> crate__ikarita__defects
  crate__ikarita__binary_ikarita -.-> crate__ikarita__parse_Uchild
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
