---
type: Part
title: "module ikarita::commands::hooks"
description: "`<name> hooks` (11b, \"The command hooks\", D188 to D190): makes the git hooks that git uses in this repository run the tool."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::hooks`

# module `ikarita::commands::hooks`

- Kind: module
- Code: [`src/commands/hooks.rs`](../../../../../src/commands/hooks.rs)

## What it does

> `<name> hooks` (11b, "The command hooks", D188 to D190): makes the git
> hooks that git uses in this repository run the tool. In the folder of
> the clone it is the installation of the setup. In a shared folder of
> `core.hooksPath` outside the worktree it writes the shared script of
> the tool, which keeps the hook that was there; only this command
> writes there. In a folder inside the worktree or of a hook manager it
> writes nothing, and prints the line to add for each event. A second
> run changes nothing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/hooks.rs:10`](../../../../../src/commands/hooks.rs#L10)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/hooks.rs:14`](../../../../../src/commands/hooks.rs#L14)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/hooks.rs:15`](../../../../../src/commands/hooks.rs#L15)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/hooks.rs:16`](../../../../../src/commands/hooks.rs#L16)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/commands/hooks.rs:17`](../../../../../src/commands/hooks.rs#L17)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/hooks.rs:19`](../../../../../src/commands/hooks.rs#L19)
- [module `ikarita::shown`](../shown.md) · approximate · `use` line · [`src/commands/hooks.rs:20`](../../../../../src/commands/hooks.rs#L20)
- [module `ikarita::skill`](../skill.md) · approximate · `use` line · [`src/commands/hooks.rs:21`](../../../../../src/commands/hooks.rs#L21)

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line · [`src/cli.rs:17`](../../../../../src/cli.rs#L17)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
