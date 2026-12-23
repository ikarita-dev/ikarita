---
type: Part
title: "module ikarita::commands::check_descriptions"
description: "The rule of the descriptions in `check` (10b, D342, D343): with a base commit, each part that the change since that commit touches and that has no description fails the check, or only warns in the mode `warn`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::check_descriptions`

# module `ikarita::commands::check_descriptions`

- Kind: module
- Code: [`src/commands/check_descriptions.rs`](../../../../../src/commands/check_descriptions.rs)

## What it does

> The rule of the descriptions in `check` (10b, D342, D343): with a
> base commit, each part that the change since that commit touches and
> that has no description fails the check, or only warns in the mode
> `warn`. With no base, the rule does not run, and in CI a note says why.
> Before a description template (D354), the rule only warns: one line
> counts the parts and names `<name> template`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:10`](../../../../../src/commands/check_descriptions.rs#L10)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:11`](../../../../../src/commands/check_descriptions.rs#L11)
- [module `ikarita::descriptions`](../descriptions.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:14`](../../../../../src/commands/check_descriptions.rs#L14)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:15`](../../../../../src/commands/check_descriptions.rs#L15)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:17`](../../../../../src/commands/check_descriptions.rs#L17)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:20`](../../../../../src/commands/check_descriptions.rs#L20)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:21`](../../../../../src/commands/check_descriptions.rs#L21)
- [module `ikarita::settings`](../settings.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:22`](../../../../../src/commands/check_descriptions.rs#L22)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:23`](../../../../../src/commands/check_descriptions.rs#L23)

## Used by

- [module `ikarita::commands::check`](check.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:11`](../../../../../src/commands/check.rs#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
