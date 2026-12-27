---
type: Part
title: "module ikarita-exec::search"
description: "The folders where the tool looks for a program (03e, 11b, D1082): the absolute folders of the `PATH` that are not in the repository."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::search`

# module `ikarita-exec::search`

- Kind: module
- Code: [`crates/exec/src/search.rs`](../../../../crates/exec/src/search.rs)

## What it does

> The folders where the tool looks for a program (03e, 11b, D1082): the
> absolute folders of the `PATH` that are not in the repository. A file of
> the repository never runs as `git`, `go` or the program of the browser,
> also when `npm run` puts `<repository>/node_modules/.bin` in the `PATH`.

## Entry points and pages

None.

## Uses

- [module `ikarita-exec::call`](call.md) · approximate · `use` line · [`crates/exec/src/search.rs:12`](../../../../crates/exec/src/search.rs#L12)

## Used by

- [module `ikarita-exec::call`](call.md) · approximate · `use` line · [`crates/exec/src/call.rs:21`](../../../../crates/exec/src/call.rs#L21)
- [module `ikarita-exec::language`](language.md) · approximate · `use` line · [`crates/exec/src/language.rs:17`](../../../../crates/exec/src/language.rs#L17)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec__call["module call"]
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__search["module search"]:::this
  crate__ikarita_exec__call -.-> crate__ikarita_exec__search
  crate__ikarita_exec__language -.-> crate__ikarita_exec__search
  crate__ikarita_exec__search -.-> crate__ikarita_exec__call
  classDef this stroke-width:3px
```
