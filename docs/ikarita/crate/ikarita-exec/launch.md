---
type: Part
title: "module ikarita-exec::launch"
description: "The start of a program that may keep running, for the program that opens the browser (10c, \"The browser\"): an empty standard input, the output to nowhere, and a wait of at most a time."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::launch`

# module `ikarita-exec::launch`

- Kind: module
- Code: [`crates/exec/src/launch.rs`](../../../../crates/exec/src/launch.rs)

## What it does

> The start of a program that may keep running, for the program that
> opens the browser (10c, "The browser"): an empty standard input, the
> output to nowhere, and a wait of at most a time. The tool never stops
> it, and a signal to the tool does not stop it.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [crate `ikarita`](../ikarita.md) · approximate · 1 relation of a part inside · [`src/commands/open/browser.rs:12`](../../../../src/commands/open/browser.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary"):::outside
  crate__ikarita_exec__launch["module launch"]:::this
  crate__ikarita -.-> crate__ikarita_exec__launch
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
