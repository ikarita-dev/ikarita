---
type: Part
title: "module ikarita-exec::regular"
description: "The read of a small regular file that can be hostile: a symbolic link, a FIFO, a socket or a device at its path is not read, the read never waits, and it stops after the limit."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::regular`

# module `ikarita-exec::regular`

- Kind: module
- Code: [`crates/exec/src/regular.rs`](../../../../crates/exec/src/regular.rs)

## What it does

> The read of a small regular file that can be hostile: a symbolic link,
> a FIFO, a socket or a device at its path is not read, the read never
> waits, and it stops after the limit. The runner reads a toolchain file
> with it, and the tool reads a `SKILL.md` with it (15).

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.
