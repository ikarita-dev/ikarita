---
type: Part
title: "module ikarita::setup::lock"
description: "The lock of the installation of the hooks (11b, \"Installing the hooks\"): one installation at a time in a clone, so that two commands at the same time never move the hook of the repository twice."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::lock`

# module `ikarita::setup::lock`

- Kind: module
- Code: [`src/setup/lock.rs`](../../../../../src/setup/lock.rs)

## What it does

> The lock of the installation of the hooks (11b, "Installing the
> hooks"): one installation at a time in a clone, so that two commands
> at the same time never move the hook of the repository twice. The
> lock is an exclusive `flock` on `<git common dir>/<name>-hooks.lock`;
> the system frees it when the process ends, so a crash leaves no stale
> lock. The file is removed before the lock is freed.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/lock.rs:14`](../../../../../src/setup/lock.rs#L14)

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:14`](../../../../../src/setup/install.rs#L14)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__setup__install["module install"]
  crate__ikarita__setup__lock["module lock"]:::this
  crate__ikarita__setup__install -.-> crate__ikarita__setup__lock
  crate__ikarita__setup__lock -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
