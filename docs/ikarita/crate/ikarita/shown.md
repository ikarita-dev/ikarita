---
type: Part
title: "module ikarita::shown"
description: "The rule of the characters that cannot be printed (10a, \"Standard output and standard error\"): in a line of text, each control character and each other character that cannot be printed is its escape, so that a file name cannot add a line, move the cursor or change a colour."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::shown`

# module `ikarita::shown`

- Kind: module
- Code: [`src/shown.rs`](../../../../src/shown.rs)

## What it does

> The rule of the characters that cannot be printed (10a, "Standard
> output and standard error"): in a line of text, each control character
> and each other character that cannot be printed is its escape, so that
> a file name cannot add a line, move the cursor or change a colour.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 5 relations of parts inside · [`src/commands/hooks.rs:20`](../../../../src/commands/hooks.rs#L20)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line · [`src/descriptions.rs:29`](../../../../src/descriptions.rs#L29)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/errors.rs:8`](../../../../src/errors.rs#L8)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/output.rs:14`](../../../../src/output.rs#L14)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita__commands["module commands"]
  crate__ikarita__descriptions["module descriptions"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__output["module output"]
  crate__ikarita__shown["module shown"]:::this
  crate__ikarita__commands -.-> crate__ikarita__shown
  crate__ikarita__descriptions -.-> crate__ikarita__shown
  crate__ikarita__errors -.-> crate__ikarita__shown
  crate__ikarita__output -.-> crate__ikarita__shown
  classDef this stroke-width:3px
```
