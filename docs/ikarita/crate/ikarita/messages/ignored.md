---
type: Part
title: "module ikarita::messages::ignored"
description: "Says which files git ignores and what that takes off the map: a map file that cannot be committed, or code with routes or tables."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::ignored`

# module `ikarita::messages::ignored`

- Kind: module
- Code: [`src/messages/ignored.rs`](../../../../../src/messages/ignored.rs)

## What it does

The description file:

> Says which files git ignores and what that takes off the map: a map file that cannot be committed, or code with routes or tables. The person reads it in the terminal.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit 010617b.

The doc comment:

> The messages about the files that git ignores: a map file, and the
> code that is therefore not on the map.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line · [`src/messages/ignored.rs:4`](../../../../../src/messages/ignored.rs#L4)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/ignored.rs:5`](../../../../../src/messages/ignored.rs#L5)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, path in the code · [`src/messages/ignored.rs:8`](../../../../../src/messages/ignored.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  crate__ikarita__messages__ignored["module ignored"]:::this
  crate__ikarita__messages__ignored -.-> crate__ikarita_git
  crate__ikarita__messages__ignored -.-> crate__ikarita_model
  crate__ikarita__messages__ignored -.-> crate__ikarita__errors
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
