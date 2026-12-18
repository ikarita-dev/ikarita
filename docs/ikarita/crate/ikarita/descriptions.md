---
type: Part
title: "module ikarita::descriptions"
description: "The rule of the descriptions (10b, 11a, D341 to D343): the parts that a change touches and that have no description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::descriptions`

# module `ikarita::descriptions`

- Kind: module
- Code: [`src/descriptions.rs`](../../../../src/descriptions.rs)

## What it does

> The rule of the descriptions (10b, 11a, D341 to D343): the parts that
> a change touches and that have no description in the code. The hook
> and `map` print them, and `check --base` fails on them.
>
> A part counts only when it can carry a description in the code: a
> code part (an App or a part inside an App) that is not a folder. The
> rule of "a part that the change touches" is in `touches`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/descriptions.rs:15`](../../../../src/descriptions.rs#L15)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/descriptions.rs:16`](../../../../src/descriptions.rs#L16)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · `use` line · [`src/descriptions.rs:17`](../../../../src/descriptions.rs#L17)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:20`](../../../../src/descriptions.rs#L20)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/descriptions.rs:21`](../../../../src/descriptions.rs#L21)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/descriptions.rs:22`](../../../../src/descriptions.rs#L22)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/descriptions.rs:23`](../../../../src/descriptions.rs#L23)
- [module `ikarita::shown`](shown.md) · approximate · `use` line · [`src/descriptions.rs:24`](../../../../src/descriptions.rs#L24)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check_descriptions.rs:12`](../../../../src/commands/check_descriptions.rs#L12)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:20`](../../../../src/hook/events.rs#L20)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita__descriptions ["module descriptions"]
    crate__ikarita__descriptions__rules["module rules"]
  end
  crate__ikarita__descriptions__rules -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::descriptions::rules`](descriptions/rules.md) · Where and how to write the description of a part, in one short sentence for each kind of each reader (D328, `15`). · uses 1, used by 0
