---
type: Part
title: "module ikarita::setup::shared"
description: "The folder of the hooks that git uses, for the command `hooks` (11b, \"The command hooks\", D188 to D190)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::shared`

# module `ikarita::setup::shared`

- Kind: module
- Code: [`src/setup/shared.rs`](../../../../../src/setup/shared.rs)

## What it does

> The folder of the hooks that git uses, for the command `hooks` (11b,
> "The command hooks", D188 to D190). With no `core.hooksPath` it is the
> folder of the clone, which the installation writes. A folder of
> `core.hooksPath` outside the worktree (for example `~/.githooks`,
> which all the repositories of a person use) gets the shared script of
> the tool, only when a person runs `hooks`: a hook that was there is
> kept as in the folder of the clone (see `kept`). A folder inside the
> worktree, and the folder of husky, get no write (D121).

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line · [`src/setup/shared.rs:13`](../../../../../src/setup/shared.rs#L13)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/setup/shared.rs:19`](../../../../../src/setup/shared.rs#L19)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/setup/shared.rs:20`](../../../../../src/setup/shared.rs#L20)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/setup/shared.rs:21`](../../../../../src/setup/shared.rs#L21)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/setup/shared.rs:22`](../../../../../src/setup/shared.rs#L22)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/shared.rs:15`](../../../../../src/setup/shared.rs#L15)
- [module `ikarita::setup::plan`](plan.md) · approximate · `use` line · [`src/setup/shared.rs:17`](../../../../../src/setup/shared.rs#L17)
- [module `ikarita::setup::script`](script.md) · approximate · `use` line · [`src/setup/shared.rs:18`](../../../../../src/setup/shared.rs#L18)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/hooks.rs:18`](../../../../../src/commands/hooks.rs#L18)
- [module `ikarita::setup::probe`](probe.md) · approximate · `use` line · [`src/setup/probe.rs:16`](../../../../../src/setup/probe.rs#L16)

Indirect: 6 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
