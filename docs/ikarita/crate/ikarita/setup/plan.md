---
type: Part
title: "module ikarita::setup::plan"
description: "What the installation does with the file of each event (11b, \"Installing the hooks\", step 3), decided from the files as they are under the lock of the installation; and the path of the binary that the scripts name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::plan`

# module `ikarita::setup::plan`

- Kind: module
- Code: [`src/setup/plan.rs`](../../../../../src/setup/plan.rs)

## What it does

> What the installation does with the file of each event (11b,
> "Installing the hooks", step 3), decided from the files as they are
> under the lock of the installation; and the path of the binary that
> the scripts name.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/plan.rs:11`](../../../../../src/setup/plan.rs#L11)
- [module `ikarita::setup::kept`](kept.md) · approximate · `use` line · [`src/setup/plan.rs:13`](../../../../../src/setup/plan.rs#L13)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line · [`src/setup/plan.rs:14`](../../../../../src/setup/plan.rs#L14)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/plan.rs:15`](../../../../../src/setup/plan.rs#L15)

Indirect: 14 more parts, through the parts above.

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line, path in the code · [`src/setup/install.rs:17`](../../../../../src/setup/install.rs#L17)
- [module `ikarita::setup::shared`](shared.md) · approximate · `use` line · [`src/setup/shared.rs:17`](../../../../../src/setup/shared.rs#L17)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__kept["module kept"]
  crate__ikarita__setup__manager["module manager"]
  crate__ikarita__setup__plan["module plan"]:::this
  crate__ikarita__setup__script["module script"]
  crate__ikarita__setup__shared["module shared"]
  crate__ikarita__setup__install -.-> crate__ikarita__setup__plan
  crate__ikarita__setup__plan -.-> crate__ikarita_model
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__kept
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__manager
  crate__ikarita__setup__plan -.-> crate__ikarita__setup__script
  crate__ikarita__setup__shared -.-> crate__ikarita__setup__plan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
