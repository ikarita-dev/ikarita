---
type: Part
title: "module ikarita::cli::help"
description: "The help texts (10a, 10b), exactly, with the name of the tool from its one definition and the version of the tool."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::cli`](../cli.md) › module `ikarita::cli::help`

# module `ikarita::cli::help`

- Kind: module
- Code: [`src/cli/help.rs`](../../../../../src/cli/help.rs)

## What it does

> The help texts (10a, 10b), exactly, with the name of the tool from its
> one definition and the version of the tool. The commands and the texts
> of the setup come from the one listing of this version.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 2 relations of parts inside · [`src/cli/help.rs:5`](../../../../../src/cli/help.rs#L5)
- [module `ikarita::cli::args`](args.md) · approximate · `use` line, path in the code · [`src/cli/help.rs:7`](../../../../../src/cli/help.rs#L7)
- [module `ikarita::cli::listing`](listing.md) · approximate · `use` line · [`src/cli/help.rs:8`](../../../../../src/cli/help.rs#L8)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__cli__args["module args"]
  crate__ikarita__cli__help["module help"]:::this
  crate__ikarita__cli__listing["module listing"]
  crate__ikarita__cli__help -.-> crate__ikarita_model
  crate__ikarita__cli__help -.-> crate__ikarita__cli__args
  crate__ikarita__cli__help -.-> crate__ikarita__cli__listing
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita__cli__help ["module help"]
    crate__ikarita__cli__help__describe["module describe"]
    crate__ikarita__cli__help__template["module template"]
  end
  crate__ikarita__cli__help__describe -.-> crate__ikarita_model
  crate__ikarita__cli__help__template -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::cli::help::describe`](help/describe.md) · The help of `describe` (29b, D521). · uses 1, used by 0
- [module `ikarita::cli::help::template`](help/template.md) · The help of `template` (23a, D358). · uses 1, used by 0
