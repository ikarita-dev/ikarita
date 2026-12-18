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

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:8`](../../../../../src/commands/check_descriptions.rs#L8)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:9`](../../../../../src/commands/check_descriptions.rs#L9)
- [module `ikarita::descriptions`](../descriptions.md) · approximate · `use` line, path in the code · [`src/commands/check_descriptions.rs:12`](../../../../../src/commands/check_descriptions.rs#L12)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:13`](../../../../../src/commands/check_descriptions.rs#L13)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:15`](../../../../../src/commands/check_descriptions.rs#L15)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:18`](../../../../../src/commands/check_descriptions.rs#L18)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:19`](../../../../../src/commands/check_descriptions.rs#L19)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line · [`src/commands/check_descriptions.rs:20`](../../../../../src/commands/check_descriptions.rs#L20)

## Used by

- [module `ikarita::commands::check`](check.md) · approximate · `use` line, path in the code · [`src/commands/check.rs:11`](../../../../../src/commands/check.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
