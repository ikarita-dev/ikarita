---
type: Part
title: "module tool::server"
description: "Serves the requests."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `tool`](../tool.md) › module `tool::server`

# module `tool::server`

- Kind: module
- Code: [`src/server.rs`](../../../../src/server.rs)

## What it does

> Serves the requests.

## Entry points and pages

None.

## Uses

None.

## Used by

- [binary `src/main.rs`](binary-tool.md) · approximate · `use` line, path in the code · [`src/main.rs:5`](../../../../src/main.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__tool__binary_tool["binary tool"]
  crate__tool__server["module server"]:::this
  crate__tool__binary_tool -.-> crate__tool__server
  classDef this stroke-width:3px
```
