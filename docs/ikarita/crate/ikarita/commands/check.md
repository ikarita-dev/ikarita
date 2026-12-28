---
type: Part
title: "module ikarita::commands::check"
description: "`<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing in the working folder."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::check`

# module `ikarita::commands::check`

- Kind: module
- Code: [`src/commands/check.rs`](../../../../../src/commands/check.rs)

## What it does

> `<name> check` (10b): compares the committed map with the map that the
> code gives, byte for byte, and writes nothing in the working folder.
> It repairs the setup and checks the hooks first (11b). With a base
> commit, it also fails when a part that the change touches has no
> description (D342, `check_descriptions`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/commands/check.rs:7`](../../../../../src/commands/check.rs#L7)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/check.rs:8`](../../../../../src/commands/check.rs#L8)
- [module `ikarita::code_tree`](../code_tree.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:15`](../../../../../src/commands/check.rs#L15)
- [module `ikarita::commands::check_descriptions`](check_descriptions.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:11`](../../../../../src/commands/check.rs#L11)
- [module `ikarita::compare`](../compare.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:16`](../../../../../src/commands/check.rs#L16)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:17`](../../../../../src/commands/check.rs#L17)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/check.rs:18`](../../../../../src/commands/check.rs#L18)
- [module `ikarita::folder`](../folder.md) · approximate · `use` line · [`src/commands/check.rs:19`](../../../../../src/commands/check.rs#L19)
- [module `ikarita::ignored`](../ignored.md) · approximate · `use` line · [`src/commands/check.rs:20`](../../../../../src/commands/check.rs#L20)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/check.rs:21`](../../../../../src/commands/check.rs#L21)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/check.rs:22`](../../../../../src/commands/check.rs#L22)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:23`](../../../../../src/commands/check.rs#L23)
- [module `ikarita::settings`](../settings.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:24`](../../../../../src/commands/check.rs#L24)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:25`](../../../../../src/commands/check.rs#L25)
- [module `ikarita::version`](../version.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/check.rs:26`](../../../../../src/commands/check.rs#L26)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line · [`src/cli.rs:19`](../../../../../src/cli.rs#L19)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
