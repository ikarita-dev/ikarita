---
type: Part
title: "module tool::store"
description: "Keeps the records."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `tool`](../tool.md) › module `tool::store`

# module `tool::store`

- Kind: module
- Code: [`src/store.rs`](../../../../src/store.rs)

## What it does

> Keeps the records.

## Entry points and pages

None.

## Uses

None.

## Used by

- [binary `src/bin/repair.rs`](binary-repair.md) · approximate · `use` line, path in the code · [`src/bin/repair.rs:1`](../../../../src/bin/repair.rs#L1)
- [binary `src/main.rs`](binary-tool.md) · approximate · path in the code · [`src/main.rs:9`](../../../../src/main.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__tool__binary_repair["binary repair"]
  crate__tool__binary_tool["binary tool"]
  crate__tool__store["module store"]:::this
  crate__tool__binary_repair -.-> crate__tool__store
  crate__tool__binary_tool -.-> crate__tool__store
  classDef this stroke-width:3px
```
