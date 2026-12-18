---
type: Part
title: "crate tool"
description: "A small tool with a library and two programs."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `tool`

# crate `tool`

- Kind: crate
- Output: library, binary
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

The `description` in `Cargo.toml`: A small tool with a library and two programs.

The doc comment:

> The library of the tool.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 5 parts inside, 0 related parts outside and 4 relations.

```mermaid
flowchart TB
  subgraph crate__tool ["crate tool · library, binary"]
    crate__tool__binary_repair["binary repair"]
    crate__tool__binary_tool["binary tool"]
    crate__tool__args["module args"]
    crate__tool__server["module server"]
    crate__tool__store["module store"]
  end
  crate__tool__binary_repair -.-> crate__tool__store
  crate__tool__binary_tool -.-> crate__tool__args
  crate__tool__binary_tool -.-> crate__tool__server
  crate__tool__binary_tool -.-> crate__tool__store
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `src/bin/repair.rs`](tool/binary-repair.md) · No description in the code. · uses 1, used by 0
- [binary `src/main.rs`](tool/binary-tool.md) · Starts the tool. · uses 3, used by 0

### Row 2

- [module `tool::args`](tool/args.md) · Reads the arguments of the command line. · uses 0, used by 1
- [module `tool::server`](tool/server.md) · Serves the requests. · uses 0, used by 1
- [module `tool::store`](tool/store.md) · Keeps the records. · uses 0, used by 2
