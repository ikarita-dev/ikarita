---
type: Part
title: "module ikarita::hook::job"
description: "The CI job file in an index, when the hook raises the version of the map (11c, \"The versions\", row `hook`): the hook changes the line of the version in the blob of the index and never runs `git add` on the file, so an unstaged edit of the person stays unstaged."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::hook`](../hook.md) › module `ikarita::hook::job`

# module `ikarita::hook::job`

- Kind: module
- Code: [`src/hook/job.rs`](../../../../../src/hook/job.rs)

## What it does

> The CI job file in an index, when the hook raises the version of the
> map (11c, "The versions", row `hook`): the hook changes the line of the
> version in the blob of the index and never runs `git add` on the file,
> so an unstaged edit of the person stays unstaged.

## Entry points and pages

None.

## Uses

- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/hook/job.rs:8`](../../../../../src/hook/job.rs#L8)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/hook/job.rs:9`](../../../../../src/hook/job.rs#L9)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/hook/job.rs:10`](../../../../../src/hook/job.rs#L10)
- [module `ikarita::setup`](../setup.md) · approximate · 1 relation of a part inside · [`src/hook/job.rs:11`](../../../../../src/hook/job.rs#L11)

## Used by

- [module `ikarita::hook::events`](events.md) · approximate · `use` line · [`src/hook/events.rs:14`](../../../../../src/hook/events.rs#L14)
- [module `ikarita::hook::replace`](replace.md) · approximate · `use` line · [`src/hook/replace.rs:12`](../../../../../src/hook/replace.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__hook__events["module events"]
  crate__ikarita__hook__job["module job"]:::this
  crate__ikarita__hook__replace["module replace"]
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__repository["module repository"]:::outside
  crate__ikarita__setup["module setup"]:::outside
  crate__ikarita__hook__events -.-> crate__ikarita__hook__job
  crate__ikarita__hook__job -.-> crate__ikarita__errors
  crate__ikarita__hook__job -.-> crate__ikarita__messages
  crate__ikarita__hook__job -.-> crate__ikarita__repository
  crate__ikarita__hook__job -.-> crate__ikarita__setup
  crate__ikarita__hook__replace -.-> crate__ikarita__hook__job
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
