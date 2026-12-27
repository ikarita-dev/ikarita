---
type: Part
title: "module ikarita::setup::probe"
description: "The check of the hooks (11b, D121): for each event, the hook file of the repository must be a regular file that the user can run, and it, or a configuration file of its hook manager, must call the tool (see `manager::calls`)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::probe`

# module `ikarita::setup::probe`

- Kind: module
- Code: [`src/setup/probe.rs`](../../../../../src/setup/probe.rs)

## What it does

> The check of the hooks (11b, D121): for each event, the hook file of
> the repository must be a regular file that the user can run, and it,
> or a configuration file of its hook manager, must call the tool (see
> `manager::calls`). When an event fails, `map` and `check` print the
> one short line `hooks-missing` at each run, `hooks` prints the line to
> add for each event (`hook-line-needed`) and the line that is from an
> earlier version (`hook-line-old`), and `open` and `share` print
> nothing (D188). A search of the lines, no parse; each file is read
> with a limit, never a FIFO or a device.

## Entry points and pages

None.

## Uses

- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/probe.rs:20`](../../../../../src/setup/probe.rs#L20)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/probe.rs:21`](../../../../../src/setup/probe.rs#L21)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/probe.rs:22`](../../../../../src/setup/probe.rs#L22)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/probe.rs:15`](../../../../../src/setup/probe.rs#L15)
- [module `ikarita::setup::manager`](manager.md) · approximate · `use` line, path in the code · [`src/setup/probe.rs:17`](../../../../../src/setup/probe.rs#L17)
- [module `ikarita::setup::shared`](shared.md) · approximate · `use` line · [`src/setup/probe.rs:19`](../../../../../src/setup/probe.rs#L19)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:18`](../../../../../src/setup/install.rs#L18)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
