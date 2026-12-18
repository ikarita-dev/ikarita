---
type: Part
title: "module ikarita::repository"
description: "The repository of a command (10a, \"The repository\"; 03a): git and its version, the root of the working folder, and the list of its files."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::repository`

# module `ikarita::repository`

- Kind: module
- Code: [`src/repository.rs`](../../../../src/repository.rs)

## What it does

> The repository of a command (10a, "The repository"; 03a): git and its
> version, the root of the working folder, and the list of its files.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line, path in the code · [`src/repository.rs:8`](../../../../src/repository.rs#L8)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/repository.rs:9`](../../../../src/repository.rs#L9)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/repository.rs:11`](../../../../src/repository.rs#L11)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/repository.rs:12`](../../../../src/repository.rs#L12)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 10 relations of parts inside · [`src/commands.rs:30`](../../../../src/commands.rs#L30)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line · [`src/descriptions.rs:27`](../../../../src/descriptions.rs#L27)
- [module `ikarita::history`](history.md) · approximate · `use` line · [`src/history.rs:36`](../../../../src/history.rs#L36)
- [module `ikarita::hook`](hook.md) · approximate · 5 relations of parts inside · [`src/hook/agents.rs:14`](../../../../src/hook/agents.rs#L14)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 4 relations of parts inside · [`src/setup.rs:30`](../../../../src/setup.rs#L30)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__descriptions["module descriptions"]
  crate__ikarita__errors["module errors"]
  crate__ikarita__history["module history"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__repository["module repository"]:::this
  crate__ikarita__setup["module setup"]
  crate__ikarita__commands -.-> crate__ikarita__repository
  crate__ikarita__descriptions -.-> crate__ikarita__repository
  crate__ikarita__history -.-> crate__ikarita__repository
  crate__ikarita__hook -.-> crate__ikarita__repository
  crate__ikarita__repository -.-> crate__ikarita_git
  crate__ikarita__repository -.-> crate__ikarita_model
  crate__ikarita__repository -.-> crate__ikarita__errors
  crate__ikarita__repository -.-> crate__ikarita__messages
  crate__ikarita__setup -.-> crate__ikarita__repository
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
