---
type: Part
title: "module ikarita::history::ages::pass::changes"
description: "What the pass knows of each commit: the changes of the files of the parts against each parent, and their hunks."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita`](../../../../ikarita.md) › [module `ikarita::history`](../../../history.md) › [module `ikarita::history::ages`](../../ages.md) › [module `ikarita::history::ages::pass`](../pass.md) › module `ikarita::history::ages::pass::changes`

# module `ikarita::history::ages::pass::changes`

- Kind: module
- Code: [`src/history/ages/pass/changes.rs`](../../../../../../../src/history/ages/pass/changes.rs)

## What it does

> What the pass knows of each commit: the changes of the files of the parts
> against each parent, and their hunks.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../../ikarita-git.md) · approximate · `use` line · [`src/history/ages/pass/changes.rs:7`](../../../../../../../src/history/ages/pass/changes.rs#L7)
- [module `ikarita::history::ages::hunks`](../hunks.md) · approximate · `use` line · [`src/history/ages/pass/changes.rs:9`](../../../../../../../src/history/ages/pass/changes.rs#L9)
- [module `ikarita::history::ages::prepare`](../prepare.md) · approximate · `use` line, path in the code · [`src/history/ages/pass/changes.rs:10`](../../../../../../../src/history/ages/pass/changes.rs#L10)

## Used by

- [module `ikarita::history::ages::pass::walk`](walk.md) · approximate · `use` line, path in the code · [`src/history/ages/pass/walk.rs:7`](../../../../../../../src/history/ages/pass/walk.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__history__ages__hunks["module hunks"]:::outside
  crate__ikarita__history__ages__pass__changes["module changes"]:::this
  crate__ikarita__history__ages__pass__walk["module walk"]
  crate__ikarita__history__ages__prepare["module prepare"]:::outside
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita_git
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__pass__changes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
