---
type: Part
title: "module ikarita::history::ages::pass::walk"
description: "The walk of one part from `HEAD` to the last change of its description, and the count of the commits after it: the rules of `git log -L` and `git rev-list` where only one line of commits is possible."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita`](../../../../ikarita.md) › [module `ikarita::history`](../../../history.md) › [module `ikarita::history::ages`](../../ages.md) › [module `ikarita::history::ages::pass`](../pass.md) › module `ikarita::history::ages::pass::walk`

# module `ikarita::history::ages::pass::walk`

- Kind: module
- Code: [`src/history/ages/pass/walk.rs`](../../../../../../../src/history/ages/pass/walk.rs)

## What it does

> The walk of one part from `HEAD` to the last change of its description,
> and the count of the commits after it: the rules of `git log -L` and
> `git rev-list` where only one line of commits is possible.

## Entry points and pages

None.

## Uses

- [module `ikarita::history::ages::hunks`](../hunks.md) · approximate · `use` line · [`src/history/ages/pass/walk.rs:5`](../../../../../../../src/history/ages/pass/walk.rs#L5)
- [module `ikarita::history::ages::pass::changes`](changes.md) · approximate · `use` line, path in the code · [`src/history/ages/pass/walk.rs:7`](../../../../../../../src/history/ages/pass/walk.rs#L7)
- [module `ikarita::history::ages::prepare`](../prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/pass/walk.rs:6`](../../../../../../../src/history/ages/pass/walk.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__history__ages__hunks["module hunks"]:::outside
  crate__ikarita__history__ages__pass__changes["module changes"]
  crate__ikarita__history__ages__pass__walk["module walk"]:::this
  crate__ikarita__history__ages__prepare["module prepare"]:::outside
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__pass__changes
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__prepare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
