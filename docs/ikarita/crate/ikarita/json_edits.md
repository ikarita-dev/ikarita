---
type: Part
title: "module ikarita::json_edits"
description: "Finds the edits that make one JSON value from another one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::json_edits`

# module `ikarita::json_edits`

- Kind: module
- Code: [`src/json_edits.rs`](../../../../src/json_edits.rs)

## What it does

The description file:

> Finds the edits that make one JSON value from another one. A local page holds them, so its button Share sends the same map as the command share.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4871be2. The code changed after this text.

The doc comment:

> The edits that make one JSON value from another one. A local page holds
> them for its button `Share` (14a, "The key `leaving`"): so the button
> sends the same map as the command `share`, and no rule is written twice.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/commands/now.rs:17`](../../../../src/commands/now.rs#L17)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]
  crate__ikarita__json_Uedits["module json_edits"]:::this
  crate__ikarita__commands -.-> crate__ikarita__json_Uedits
  classDef this stroke-width:3px
```
