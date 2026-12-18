---
type: Part
title: "module tool::args"
description: "Reads the arguments of the command line."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `tool`](../tool.md) › module `tool::args`

# module `tool::args`

- Kind: module
- Code: [`src/args.rs`](../../../../src/args.rs)

## What it does

> Reads the arguments of the command line.

## Entry points and pages

None.

## Uses

None.

## Used by

- [binary `src/main.rs`](binary-tool.md) · approximate · path in the code · [`src/main.rs:8`](../../../../src/main.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__tool__binary_tool["binary tool"]
  crate__tool__args["module args"]:::this
  crate__tool__binary_tool -.-> crate__tool__args
  classDef this stroke-width:3px
```
