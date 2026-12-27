---
type: Part
title: "module ikarita::skill"
description: "The skill (15): the text that tells an agent how to use the tool."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::skill`

# module `ikarita::skill`

- Kind: module
- Code: [`src/skill.rs`](../../../../src/skill.rs)

## What it does

> The skill (15): the text that tells an agent how to use the tool. The
> binary holds the text of `skill/SKILL.md`; this module gives it with
> the name and the version, the targets where `skill` installs it, and
> the note `skill-outdated` of `map` and `open`.

## Entry points and pages

None.

## Uses

- [content folder `skill`](../../data-store/content-folder-skill.md) · approximate · reads `skill` · [`src/skill.rs:19`](../../../../src/skill.rs#L19)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · 1 relation of a part inside · [`src/skill/mark.rs:39`](../../../../src/skill/mark.rs#L39)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 2 relations of parts inside · [`src/skill.rs:14`](../../../../src/skill.rs#L14)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/skill.rs:16`](../../../../src/skill.rs#L16)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/skill/at_map.rs:17`](../../../../src/skill/at_map.rs#L17)
- [module `ikarita::version`](version.md) · approximate · 1 relation of a part inside · [`src/skill/at_map.rs:18`](../../../../src/skill/at_map.rs#L18)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/skill/install.rs:12`](../../../../src/skill/install.rs#L12)

Indirect: 45 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 7 relations of parts inside · [`src/commands/first_map.rs:22`](../../../../src/commands/first_map.rs#L22)
- [module `ikarita::secret`](secret.md) · approximate · `use` line · [`src/secret.rs:18`](../../../../src/secret.rs#L18)
- [module `ikarita::setup`](setup.md) · approximate · `use` line · [`src/setup.rs:34`](../../../../src/setup.rs#L34)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:20`](../../../../src/sharing/record.rs#L20)

Indirect: 24 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 7 related parts outside and 12 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::skill::at_map`](skill/at_map.md) · The skill at `map` (15, "The skill at `map`"; D327): the first map of a repository installs the skill in the folders of the agent tools that the person has, and each map updates an older skill of the tool. · uses 6, used by 1

### Row 2

- [module `ikarita::skill::install`](skill/install.md) · The installation of the skill in one target (15, "The steps for each target"). · uses 2, used by 2
- [module `ikarita::skill::mark`](skill/mark.md) · The mark of the tool in a `SKILL.md` (15, "The header"): the key `<name>-version` inside `metadata`. · uses 2, used by 2
