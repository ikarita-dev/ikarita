---
type: Part
title: "module ikarita::history::ages::pass"
description: "The ages from one pass over the history (13b, \"One pass for many ages\"): the same results as the two git calls of each part, only where the pass proves them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::history`](../../history.md) › [module `ikarita::history::ages`](../ages.md) › module `ikarita::history::ages::pass`

# module `ikarita::history::ages::pass`

- Kind: module
- Code: [`src/history/ages/pass.rs`](../../../../../../src/history/ages/pass.rs)

## What it does

> The ages from one pass over the history (13b, "One pass for many ages"):
> the same results as the two git calls of each part, only where the pass
> proves them. Each other part goes to git as before.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/history/ages/pass.rs:11`](../../../../../../src/history/ages/pass.rs#L11)
- [module `ikarita::history::ages::calls`](calls.md) · approximate · `use` line · [`src/history/ages/pass.rs:13`](../../../../../../src/history/ages/pass.rs#L13)
- [module `ikarita::history::ages::hunks`](hunks.md) · approximate · 2 relations of parts inside · [`src/history/ages/pass/changes.rs:9`](../../../../../../src/history/ages/pass/changes.rs#L9)
- [module `ikarita::history::ages::prepare`](prepare.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/history/ages/pass.rs:14`](../../../../../../src/history/ages/pass.rs#L14)
- [module `ikarita::history::ages::store`](store.md) · approximate · `use` line · [`src/history/ages/pass.rs:15`](../../../../../../src/history/ages/pass.rs#L15)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita::history::ages::store`](store.md) · approximate · `use` line, path in the code · [`src/history/ages/store.rs:16`](../../../../../../src/history/ages/store.rs#L16)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__history__ages__calls["module calls"]
  crate__ikarita__history__ages__hunks["module hunks"]
  crate__ikarita__history__ages__pass["module pass"]:::this
  crate__ikarita__history__ages__prepare["module prepare"]
  crate__ikarita__history__ages__store["module store"]
  crate__ikarita__history__ages__pass -.-> crate__ikarita_git
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__calls
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__pass -.-> crate__ikarita__history__ages__store
  crate__ikarita__history__ages__store -.-> crate__ikarita__history__ages__pass
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 6 relations.

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__history__ages__hunks["module hunks"]:::outside
  crate__ikarita__history__ages__prepare["module prepare"]:::outside
  subgraph crate__ikarita__history__ages__pass ["module pass"]
    crate__ikarita__history__ages__pass__changes["module changes"]
    crate__ikarita__history__ages__pass__walk["module walk"]
  end
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita_git
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__pass__changes -.-> crate__ikarita__history__ages__prepare
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__hunks
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__pass__changes
  crate__ikarita__history__ages__pass__walk -.-> crate__ikarita__history__ages__prepare
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::history::ages::pass::walk`](pass/walk.md) · The walk of one part from `HEAD` to the last change of its description, and the count of the commits after it: the rules of `git log -L` and `git rev-list` where only one line of commits is possible. · uses 3, used by 0

### Row 2

- [module `ikarita::history::ages::pass::changes`](pass/changes.md) · What the pass knows of each commit: the changes of the files of the parts against each parent, and their hunks. · uses 3, used by 1
