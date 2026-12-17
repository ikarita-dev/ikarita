---
type: Part
title: "module ikarita::setup::kept"
description: "The kept hook of the repository (11b): a hook that the tool did not write moves to `<hooks>/before-<name>/<event>`, a folder of its own, so that its file name is still the name of its event (a hook that dispatches on `basename \"$0\"` still works)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::kept`

# module `ikarita::setup::kept`

- Kind: module
- Code: [`src/setup/kept.rs`](../../../../../src/setup/kept.rs)

## What it does

> The kept hook of the repository (11b): a hook that the tool did not
> write moves to `<hooks>/before-<name>/<event>`, a folder of its own,
> so that its file name is still the name of its event (a hook that
> dispatches on `basename "$0"` still works). A file keeps its mode; a
> symbolic link stays a link to the same target. An older kept hook with
> other bytes moves to `<event>.<n>`, which does not run. Nothing is
> deleted.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/kept.rs:14`](../../../../../src/setup/kept.rs#L14)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/kept.rs:17`](../../../../../src/setup/kept.rs#L17)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line · [`src/setup/kept.rs:16`](../../../../../src/setup/kept.rs#L16)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:15`](../../../../../src/setup/install.rs#L15)
- [module `ikarita::setup::plan`](plan.md) · approximate · `use` line · [`src/setup/plan.rs:13`](../../../../../src/setup/plan.rs#L13)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__messages["module messages"]:::outside
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__kept["module kept"]:::this
  crate__ikarita__setup__manager["module manager"]
  crate__ikarita__setup__plan["module plan"]
  crate__ikarita__setup__install -.-> crate__ikarita__setup__kept
  crate__ikarita__setup__kept -.-> crate__ikarita_model
  crate__ikarita__setup__kept -.-> crate__ikarita__messages
  crate__ikarita__setup__kept -.-> crate__ikarita__setup__manager
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__kept
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
