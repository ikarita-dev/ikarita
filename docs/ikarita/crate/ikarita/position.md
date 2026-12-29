---
type: Part
title: "module ikarita::position"
description: "The position text that `open` and `share` take (10a, \"The position text\"; 12f, \"The text\"): the strict check of its steps 1 to 4, and its canonical text, which becomes `start` of the snapshot (14a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::position`

# module `ikarita::position`

- Kind: module
- Code: [`src/position.rs`](../../../../src/position.rs)

## What it does

> The position text that `open` and `share` take (10a, "The position
> text"; 12f, "The text"): the strict check of its steps 1 to 4, and its
> canonical text, which becomes `start` of the snapshot (14a).

## Entry points and pages

None.

## Uses

- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/position.rs:5`](../../../../src/position.rs#L5)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/position.rs:6`](../../../../src/position.rs#L6)

Indirect: 50 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 4 relations of parts inside · [`src/commands/comment/link.rs:16`](../../../../src/commands/comment/link.rs#L16)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/serve/routes.rs:14`](../../../../src/serve/routes.rs#L14)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__position["module position"]:::this
  crate__ikarita__serve["module serve"]
  crate__ikarita__commands -.-> crate__ikarita__position
  crate__ikarita__position -.-> crate__ikarita__errors
  crate__ikarita__position -.-> crate__ikarita__messages
  crate__ikarita__serve -.-> crate__ikarita__position
  classDef this stroke-width:3px
```
