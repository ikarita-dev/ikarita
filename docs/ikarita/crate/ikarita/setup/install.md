---
type: Part
title: "module ikarita::setup::install"
description: "Installing the hooks and the merge setting (11b, \"Installing the hooks\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::install`

# module `ikarita::setup::install`

- Kind: module
- Code: [`src/setup/install.rs`](../../../../../src/setup/install.rs)

## What it does

> Installing the hooks and the merge setting (11b, "Installing the
> hooks"). With `core.hooksPath` the tool writes no hook (D121). The
> script of a known hook manager stays (see `manager`). Another hook
> that the tool did not write is kept as `before-<name>/<event>` (see
> `kept`), never deleted. One installation at a time (see `lock`). With
> `--dry-run` it only says what it would do. The merge setting follows
> the hooks that call the tool (see `driver`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/install.rs:12`](../../../../../src/setup/install.rs#L12)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/setup/install.rs:21`](../../../../../src/setup/install.rs#L21)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/install.rs:23`](../../../../../src/setup/install.rs#L23)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/install.rs:25`](../../../../../src/setup/install.rs#L25)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/install.rs:26`](../../../../../src/setup/install.rs#L26)
- [module `ikarita::setup::driver`](driver.md) · approximate · `use` line · [`src/setup/install.rs:14`](../../../../../src/setup/install.rs#L14)
- [module `ikarita::setup::kept`](kept.md) · approximate · `use` line · [`src/setup/install.rs:15`](../../../../../src/setup/install.rs#L15)
- [module `ikarita::setup::lock`](lock.md) · approximate · `use` line · [`src/setup/install.rs:16`](../../../../../src/setup/install.rs#L16)
- [module `ikarita::setup::plan`](plan.md) · approximate · `use` line, path in the code · [`src/setup/install.rs:17`](../../../../../src/setup/install.rs#L17)
- [module `ikarita::setup::probe`](probe.md) · approximate · `use` line · [`src/setup/install.rs:18`](../../../../../src/setup/install.rs#L18)
- [module `ikarita::setup::safe_write`](safe_write.md) · approximate · `use` line · [`src/setup/install.rs:19`](../../../../../src/setup/install.rs#L19)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/install.rs:20`](../../../../../src/setup/install.rs#L20)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 2 relations of parts inside · [`src/commands/first_map.rs:20`](../../../../../src/commands/first_map.rs#L20)
- [module `ikarita::setup::probe`](probe.md) · approximate · `use` line · [`src/setup/probe.rs:15`](../../../../../src/setup/probe.rs#L15)
- [module `ikarita::setup::shared`](shared.md) · approximate · `use` line · [`src/setup/shared.rs:16`](../../../../../src/setup/shared.rs#L16)

Indirect: 5 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
