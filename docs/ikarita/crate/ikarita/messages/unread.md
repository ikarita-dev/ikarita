---
type: Part
title: "module ikarita::messages::unread"
description: "Tells the person in the terminal which file to repair, what is missing on the map because of it, and that it comes back."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::messages`](../messages.md) › module `ikarita::messages::unread`

# module `ikarita::messages::unread`

- Kind: module
- Code: [`src/messages/unread.rs`](../../../../../src/messages/unread.rs)

## What it does

The description file:

> Tells the person in the terminal which file to repair, what is missing on the map because of it, and that it comes back.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 9625c8f. The code changed after this text.

The doc comment:

> The words for a file that says which parts there are, and that the tool
> could not read (10d, `manifest-unread`; D1012).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/messages/unread.rs:4`](../../../../../src/messages/unread.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages__unread["module unread"]:::this
  crate__ikarita__messages__unread -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
