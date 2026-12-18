---
type: Part
title: "binary src/main.rs"
description: "Starts the tool."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `tool`](../tool.md) › binary `src/main.rs`

# binary `src/main.rs`

- Kind: binary
- Code: [`src/main.rs`](../../../../src/main.rs)

## What it does

> Starts the tool.

## Entry points and pages

None.

## Uses

- [module `tool::args`](args.md) · approximate · path in the code · [`src/main.rs:8`](../../../../src/main.rs#L8)
- [module `tool::server`](server.md) · approximate · `use` line, path in the code · [`src/main.rs:5`](../../../../src/main.rs#L5)
- [module `tool::store`](store.md) · approximate · path in the code · [`src/main.rs:9`](../../../../src/main.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__tool__binary_tool["binary tool"]:::this
  crate__tool__args["module args"]
  crate__tool__server["module server"]
  crate__tool__store["module store"]
  crate__tool__binary_tool -.-> crate__tool__args
  crate__tool__binary_tool -.-> crate__tool__server
  crate__tool__binary_tool -.-> crate__tool__store
  classDef this stroke-width:3px
```
