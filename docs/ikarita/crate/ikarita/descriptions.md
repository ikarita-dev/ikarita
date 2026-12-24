---
type: Part
title: "module ikarita::descriptions"
description: "The rule of the descriptions (10b, 11a, D341 to D343, D594): the parts that a change touches and that have no description."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::descriptions`

# module `ikarita::descriptions`

- Kind: module
- Code: [`src/descriptions.rs`](../../../../src/descriptions.rs)

## What it does

> The rule of the descriptions (10b, 11a, D341 to D343, D594): the parts
> that a change touches and that have no description. The hook and `map`
> print them, and `check --base` names them.
>
> A part counts only when a person expects a description of it: a code
> part (an App or a part inside an App) that is not a folder. The rule of
> "a part that the change touches" is in `touches`. A part whose
> description file git ignores never counts (29a, D593).

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/descriptions.rs:16`](../../../../src/descriptions.rs#L16)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/descriptions.rs:17`](../../../../src/descriptions.rs#L17)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · `use` line · [`src/descriptions.rs:18`](../../../../src/descriptions.rs#L18)
- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/descriptions.rs:21`](../../../../src/descriptions.rs#L21)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:22`](../../../../src/descriptions.rs#L22)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/descriptions.rs:23`](../../../../src/descriptions.rs#L23)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/descriptions.rs:24`](../../../../src/descriptions.rs#L24)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/descriptions.rs:25`](../../../../src/descriptions.rs#L25)
- [module `ikarita::shown`](shown.md) · approximate · `use` line · [`src/descriptions.rs:26`](../../../../src/descriptions.rs#L26)

Indirect: 33 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check_descriptions.rs:13`](../../../../src/commands/check_descriptions.rs#L13)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:21`](../../../../src/hook/events.rs#L21)

Indirect: 16 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__description_Ufile["module description_file"]:::outside
  subgraph crate__ikarita__descriptions ["module descriptions"]
    crate__ikarita__descriptions__rules["module rules"]
  end
  crate__ikarita__descriptions__rules -.-> crate__ikarita_model
  crate__ikarita__descriptions__rules -.-> crate__ikarita__description_Ufile
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::descriptions::rules`](descriptions/rules.md) · The line that says how to describe a part (29b, D519): the command, with the path of the part as one word of a shell. · uses 2, used by 0
