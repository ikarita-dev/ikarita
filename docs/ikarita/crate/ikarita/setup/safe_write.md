---
type: Part
title: "module ikarita::setup::safe_write"
description: "The writing of a file of the setup (11b, 11c): the new bytes go to a temporary file in the same folder, get their mode, and are renamed onto the file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::safe_write`

# module `ikarita::setup::safe_write`

- Kind: module
- Code: [`src/setup/safe_write.rs`](../../../../../src/setup/safe_write.rs)

## What it does

> The writing of a file of the setup (11b, 11c): the new bytes go to a
> temporary file in the same folder, get their mode, and are renamed onto
> the file. The tool never writes through a symbolic link: each folder on
> the way inside the root is a real folder, or does not exist yet.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/safe_write.rs:11`](../../../../../src/setup/safe_write.rs#L11)
- [module `ikarita::place`](../place.md) · approximate · `use` line, path in the code · [`src/setup/safe_write.rs:13`](../../../../../src/setup/safe_write.rs#L13)
- [module `ikarita::write`](../write.md) · approximate · `use` line · [`src/setup/safe_write.rs:14`](../../../../../src/setup/safe_write.rs#L14)

## Used by

- [module `ikarita::agents`](../agents.md) · approximate · `use` line · [`src/agents.rs:27`](../../../../../src/agents.rs#L27)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line · [`src/description_file.rs:28`](../../../../../src/description_file.rs#L28)
- [module `ikarita::hook`](../hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:27`](../../../../../src/hook/events.rs#L27)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line · [`src/setup/ci_job.rs:14`](../../../../../src/setup/ci_job.rs#L14)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:19`](../../../../../src/setup/install.rs#L19)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__agents["module agents"]:::outside
  crate__ikarita__description_Ufile["module description_file"]:::outside
  crate__ikarita__hook["module hook"]:::outside
  crate__ikarita__place["module place"]:::outside
  crate__ikarita__setup__ci_Ujob["module ci_job"]
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__safe_Uwrite["module safe_write"]:::this
  crate__ikarita__write["module write"]:::outside
  crate__ikarita__agents -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__description_Ufile -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__hook -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__setup__ci_Ujob -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__setup__install -.-> crate__ikarita__setup__safe_Uwrite
  crate__ikarita__setup__safe_Uwrite -.-> crate__ikarita_model
  crate__ikarita__setup__safe_Uwrite -.-> crate__ikarita__place
  crate__ikarita__setup__safe_Uwrite -.-> crate__ikarita__write
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
