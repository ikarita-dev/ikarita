---
type: Part
title: "module ikarita-exec::channel"
description: "The channel of a toolchain file of the repository (03e)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::channel`

# module `ikarita-exec::channel`

- Kind: module
- Code: [`crates/exec/src/channel.rs`](../../../../crates/exec/src/channel.rs)

## What it does

> The channel of a toolchain file of the repository (03e). `cargo` runs
> in `/`, so that `rustup` reads no toolchain file of the repository: a
> `path` toolchain is a program of the repository. The runner reads the
> file itself and gives only a channel name to `rustup`, never a path.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:18`](../../../../crates/exec/src/language.rs#L18)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec__channel["module channel"]:::this
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__language -.-> crate__ikarita_exec__channel
  classDef this stroke-width:3px
```
