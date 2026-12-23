---
type: Part
title: "module ikarita::history::ages::hunks"
description: "The hunks of `git diff -U0` and the lines of a range at `HEAD` (13b, \"Changes that are not committed\", step 4)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::hunks`

# module `ikarita::history::ages::hunks`

- Kind: module
- Code: [`src/history/ages/hunks.rs`](../../../../../../src/history/ages/hunks.rs)

## What it does

> The hunks of `git diff -U0` and the lines of a range at `HEAD` (13b,
> "Changes that are not committed", step 4). Pure functions.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::descriptions`](../../descriptions.md) · approximate · `use` line, path in the code · [`src/descriptions.rs:22`](../../../../../../src/descriptions.rs#L22)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/prepare.rs:12`](../../../../../../src/history/ages/prepare.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__descriptions["module descriptions"]:::outside
  crate__ikarita__history__ages__hunks["module hunks"]:::this
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__descriptions -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__prepare -.-> crate__ikarita__history__ages__hunks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
