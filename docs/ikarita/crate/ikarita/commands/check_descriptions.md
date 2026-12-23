---
type: Part
title: "module ikarita::commands::check_descriptions"
description: "The rule of the descriptions in `check` (10b, D342, D343, D594): with a base commit, each part that the change since that commit touches and that has no description is a warning."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::check_descriptions`

# module `ikarita::commands::check_descriptions`

- Kind: module
- Code: [`src/commands/check_descriptions.rs`](../../../../../src/commands/check_descriptions.rs)

## What it does

> The rule of the descriptions in `check` (10b, D342, D343, D594): with a
> base commit, each part that the change since that commit touches and
> that has no description is a warning. It fails the check only when the
> repository asks for it: `required = true` in `<name>.toml`, or the mode
> `fail`. With no base, the rule does not run, and in CI a note says why.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:9`](../../../../../src/commands/check_descriptions.rs#L9)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:10`](../../../../../src/commands/check_descriptions.rs#L10)
- [module `ikarita::descriptions`](../descriptions.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:13`](../../../../../src/commands/check_descriptions.rs#L13)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:14`](../../../../../src/commands/check_descriptions.rs#L14)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:16`](../../../../../src/commands/check_descriptions.rs#L16)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:19`](../../../../../src/commands/check_descriptions.rs#L19)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:20`](../../../../../src/commands/check_descriptions.rs#L20)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:21`](../../../../../src/commands/check_descriptions.rs#L21)

## Used by

- [module `ikarita::commands::check`](check.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:11`](../../../../../src/commands/check.rs#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
