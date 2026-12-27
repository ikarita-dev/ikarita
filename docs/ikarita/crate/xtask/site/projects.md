---
type: Part
title: "module xtask::site::projects"
description: "The maps of known public projects (the page Examples): for each file `share-service/site/examples/<name>.json`, a snapshot at one commit of the project, one page `site/examples/<name>.html`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `xtask`](../../xtask.md) › [module `xtask::site`](../site.md) › module `xtask::site::projects`

# module `xtask::site::projects`

- Kind: module
- Code: [`xtask/src/site/projects.rs`](../../../../../xtask/src/site/projects.rs)

## What it does

> The maps of known public projects (the page Examples): for each file
> `share-service/site/examples/<name>.json`, a snapshot at one commit of
> the project, one page `site/examples/<name>.html`.
>
> A map stays as it is until someone makes it again
> (`tests/browser/pictures/make.js projects`). So its page uses the view
> of the version that made it, not the view of this version: the service
> keeps the view of each version (D84).

## Entry points and pages

None.

## Uses

- [crate `ikarita-view`](../../ikarita-view.md) · approximate · 1 relation of a part inside · [`xtask/src/site/projects.rs:12`](../../../../../xtask/src/site/projects.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_view("crate ikarita-view · library"):::outside
  crate__xtask__site__projects["module projects"]:::this
  crate__xtask__site__projects -.-> crate__ikarita_view
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
