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
> hooks"). With `core.hooksPath` the tool writes nothing (D121). A hook
> that the tool did not write is kept as `before-<name>/<event>` (see
> `kept`), never deleted. With `--dry-run` it only says what it would do.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/install.rs:9`](../../../../../src/setup/install.rs#L9)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/setup/install.rs:14`](../../../../../src/setup/install.rs#L14)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/install.rs:16`](../../../../../src/setup/install.rs#L16)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/install.rs:19`](../../../../../src/setup/install.rs#L19)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/install.rs:20`](../../../../../src/setup/install.rs#L20)
- [module `ikarita::setup::kept`](kept.md) · approximate · `use` line · [`src/setup/install.rs:11`](../../../../../src/setup/install.rs#L11)
- [module `ikarita::setup::safe_write`](safe_write.md) · approximate · `use` line · [`src/setup/install.rs:12`](../../../../../src/setup/install.rs#L12)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/install.rs:13`](../../../../../src/setup/install.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/first_map.rs:18`](../../../../../src/commands/first_map.rs#L18)
- [module `ikarita::setup::probe`](probe.md) · approximate · `use` line · [`src/setup/probe.rs:13`](../../../../../src/setup/probe.rs#L13)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
