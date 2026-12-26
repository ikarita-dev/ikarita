---
type: Part
title: "module ikarita::defects"
description: "Turns each defect of the tool into the error internal with its place, so that a stop never comes without a message."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::defects`

# module `ikarita::defects`

- Kind: module
- Code: [`src/defects.rs`](../../../../src/defects.rs)

## What it does

The description file:

> Turns each defect of the tool into the error internal with its place, so that a stop never comes without a message.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 916fe2c. The code changed after this text.

The doc comment:

> A panic is a defect of the tool (07a, 10d): the person gets the error
> `internal` with the place in the code, and never a stop with no message.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, path in the code · [`src/defects.rs:7`](../../../../src/defects.rs#L7)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code · [`src/defects.rs:9`](../../../../src/defects.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](binary-ikarita.md) · approximate · path in the code · [`src/main.rs:20`](../../../../src/main.rs#L20)
- [module `ikarita::cli`](cli.md) · approximate · `use` line · [`src/cli.rs:18`](../../../../src/cli.rs#L18)
- [module `ikarita::hook`](hook.md) · approximate · `use` line · [`src/hook.rs:17`](../../../../src/hook.rs#L17)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__binary_ikarita["binary ikarita"]
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita__cli["module cli"]
  crate__ikarita__defects["module defects"]:::this
  crate__ikarita__errors["module errors"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__binary_ikarita -.-> crate__ikarita__defects
  crate__ikarita__cli -.-> crate__ikarita__defects
  crate__ikarita__defects -.-> crate__ikarita_core
  crate__ikarita__defects -.-> crate__ikarita__errors
  crate__ikarita__hook -.-> crate__ikarita__defects
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
