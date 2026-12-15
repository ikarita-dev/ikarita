---
type: Part
title: "module ikarita::history::point"
description: "The compared point (13a, \"The compared point\"): the default rule, `--since`, the words that the page shows, and the value `Compared` of a snapshot (14a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::point`

# module `ikarita::history::point`

- Kind: module
- Code: [`src/history/point.rs`](../../../../../src/history/point.rs)

## What it does

> The compared point (13a, "The compared point"): the default rule,
> `--since`, the words that the page shows, and the value `Compared` of a
> snapshot (14a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/history/point.rs:7`](../../../../../src/history/point.rs#L7)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/history/point.rs:12`](../../../../../src/history/point.rs#L12)
- [module `ikarita::history::looks`](looks.md) · approximate · `use` line · [`src/history/point.rs:10`](../../../../../src/history/point.rs#L10)
- [module `ikarita::history::time`](time.md) · approximate · `use` line · [`src/history/point.rs:11`](../../../../../src/history/point.rs#L11)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/history/point.rs:13`](../../../../../src/history/point.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__history__looks["module looks"]
  crate__ikarita__history__point["module point"]:::this
  crate__ikarita__history__time["module time"]
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__history__point -.-> crate__ikarita_git
  crate__ikarita__history__point -.-> crate__ikarita__errors
  crate__ikarita__history__point -.-> crate__ikarita__history__looks
  crate__ikarita__history__point -.-> crate__ikarita__history__time
  crate__ikarita__history__point -.-> crate__ikarita__messages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
