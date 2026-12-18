---
type: Part
title: "module ikarita::skill::at_map"
description: "The skill at `map` (15, \"The skill at `map`\"; D327): the first map of a repository installs the skill in the folders of the agent tools that the person has, and each map updates an older skill of the tool."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::skill`](../skill.md) › module `ikarita::skill::at_map`

# module `ikarita::skill::at_map`

- Kind: module
- Code: [`src/skill/at_map.rs`](../../../../../src/skill/at_map.rs)

## What it does

> The skill at `map` (15, "The skill at `map`"; D327): the first map of a
> repository installs the skill in the folders of the agent tools that
> the person has, and each map updates an older skill of the tool. It
> never writes over a skill that the tool did not write, never makes the
> folder of an agent tool, and does nothing in CI or when the person
> turns it off.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/skill/at_map.rs:12`](../../../../../src/skill/at_map.rs#L12)
- [module `ikarita::messages`](../messages.md) · approximate · path in the code · [`src/skill/at_map.rs:100`](../../../../../src/skill/at_map.rs#L100)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line · [`src/skill/at_map.rs:17`](../../../../../src/skill/at_map.rs#L17)
- [module `ikarita::skill::install`](install.md) · approximate · `use` line, path in the code · [`src/skill/at_map.rs:14`](../../../../../src/skill/at_map.rs#L14)
- [module `ikarita::skill::mark`](mark.md) · approximate · `use` line, path in the code · [`src/skill/at_map.rs:15`](../../../../../src/skill/at_map.rs#L15)
- [module `ikarita::version`](../version.md) · approximate · `use` line, path in the code · [`src/skill/at_map.rs:18`](../../../../../src/skill/at_map.rs#L18)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 1 relation of a part inside · [`src/commands/first_map.rs:19`](../../../../../src/commands/first_map.rs#L19)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
