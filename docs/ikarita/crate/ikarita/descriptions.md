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
>
> Before a description template (D354), the hook and `check` only count
> the parts and name `<name> template`; after it, each line names the
> file of a part.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/descriptions.rs:19`](../../../../src/descriptions.rs#L19)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/descriptions.rs:20`](../../../../src/descriptions.rs#L20)
- [crate `ikarita-reader-js`](../ikarita-reader-js.md) · approximate · `use` line, and 1 relation of a part inside · [`src/descriptions.rs:21`](../../../../src/descriptions.rs#L21)
- [module `ikarita::description_file`](description_file.md) · approximate · 1 relation of a part inside · [`src/descriptions/rules.rs:11`](../../../../src/descriptions/rules.rs#L11)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:24`](../../../../src/descriptions.rs#L24)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 1 relation of a part inside · [`src/descriptions.rs:25`](../../../../src/descriptions.rs#L25)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/descriptions.rs:26`](../../../../src/descriptions.rs#L26)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/descriptions.rs:27`](../../../../src/descriptions.rs#L27)
- [module `ikarita::settings`](settings.md) · approximate · `use` line, path in the code · [`src/descriptions.rs:28`](../../../../src/descriptions.rs#L28)
- [module `ikarita::shown`](shown.md) · approximate · `use` line · [`src/descriptions.rs:29`](../../../../src/descriptions.rs#L29)

Indirect: 29 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check_descriptions.rs:14`](../../../../src/commands/check_descriptions.rs#L14)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:21`](../../../../src/hook/events.rs#L21)
- [module `ikarita::proposed`](proposed.md) · approximate · `use` line · [`src/proposed.rs:14`](../../../../src/proposed.rs#L14)

Indirect: 15 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js("crate ikarita-reader-js · library"):::outside
  crate__ikarita__description_Ufile["module description_file"]:::outside
  crate__ikarita__messages["module messages"]:::outside
  subgraph crate__ikarita__descriptions ["module descriptions"]
    crate__ikarita__descriptions__rules["module rules"]
  end
  crate__ikarita__descriptions__rules -.-> crate__ikarita_model
  crate__ikarita__descriptions__rules -.-> crate__ikarita_reader_js
  crate__ikarita__descriptions__rules -.-> crate__ikarita__description_Ufile
  crate__ikarita__descriptions__rules -.-> crate__ikarita__messages
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::descriptions::rules`](descriptions/rules.md) · Where and how to write the description of a part, in one short sentence for each kind of each reader (D328, `15`). · uses 4, used by 0
