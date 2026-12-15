---
type: Part
title: "module ikarita::history::time"
description: "The times of the change view: seconds since 1970 in UTC, written as `YYYY-MM-DDTHH:MM:SSZ`, and the calendar date `YYYY-MM-DD` (13a, 13b, D141)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::time`

# module `ikarita::history::time`

- Kind: module
- Code: [`src/history/time.rs`](../../../../../src/history/time.rs)

## What it does

> The times of the change view: seconds since 1970 in UTC, written as
> `YYYY-MM-DDTHH:MM:SSZ`, and the calendar date `YYYY-MM-DD` (13a, 13b,
> D141). The days are those of the proleptic Gregorian calendar.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/open.rs:15`](../../../../../src/commands/open.rs#L15)
- [module `ikarita::history::ages`](ages.md) · approximate · `use` line · [`src/history/ages.rs:16`](../../../../../src/history/ages.rs#L16)
- [module `ikarita::history::looks`](looks.md) · approximate · `use` line · [`src/history/looks.rs:14`](../../../../../src/history/looks.rs#L14)
- [module `ikarita::history::point`](point.md) · approximate · `use` line · [`src/history/point.rs:11`](../../../../../src/history/point.rs#L11)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line · [`src/snapshot.rs:11`](../../../../../src/snapshot.rs#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__history__ages["module ages"]
  crate__ikarita__history__looks["module looks"]
  crate__ikarita__history__point["module point"]
  crate__ikarita__history__time["module time"]:::this
  crate__ikarita__snapshot["module snapshot"]:::outside
  crate__ikarita__commands -.-> crate__ikarita__history__time
  crate__ikarita__history__ages -.-> crate__ikarita__history__time
  crate__ikarita__history__looks -.-> crate__ikarita__history__time
  crate__ikarita__history__point -.-> crate__ikarita__history__time
  crate__ikarita__snapshot -.-> crate__ikarita__history__time
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
