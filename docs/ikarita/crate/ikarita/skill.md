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

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · 1 relation of a part inside · [`src/skill/mark.rs:39`](../../../../src/skill/mark.rs#L39)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`src/skill.rs:13`](../../../../src/skill.rs#L13)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code · [`src/skill.rs:15`](../../../../src/skill.rs#L15)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/skill/install.rs:12`](../../../../src/skill/install.rs#L12)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 7 relations of parts inside · [`src/commands/first_map.rs:19`](../../../../src/commands/first_map.rs#L19)
- [module `ikarita::setup`](setup.md) · approximate · `use` line · [`src/setup.rs:31`](../../../../src/setup.rs#L31)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:20`](../../../../src/sharing/record.rs#L20)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__setup["module setup"]
  crate__ikarita__sharing["module sharing"]
  crate__ikarita__skill["module skill"]:::this
  crate__ikarita__write["module write"]
  crate__ikarita__commands -.-> crate__ikarita__skill
  crate__ikarita__setup -.-> crate__ikarita__skill
  crate__ikarita__sharing -.-> crate__ikarita__skill
  crate__ikarita__skill -.-> crate__ikarita_exec
  crate__ikarita__skill -.-> crate__ikarita_model
  crate__ikarita__skill -.-> crate__ikarita__messages
  crate__ikarita__skill -.-> crate__ikarita__write
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]:::outside
  crate__ikarita__write["module write"]:::outside
  subgraph crate__ikarita__skill ["module skill"]
    crate__ikarita__skill__install["module install"]
    crate__ikarita__skill__mark["module mark"]
  end
  crate__ikarita__commands -.-> crate__ikarita__skill__install
  crate__ikarita__skill__install -.-> crate__ikarita__skill__mark
  crate__ikarita__skill__install -.-> crate__ikarita__write
  crate__ikarita__skill__mark -.-> crate__ikarita_exec
  crate__ikarita__skill__mark -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::skill::install`](skill/install.md) · The installation of the skill in one target (15, "The steps for each target"). · uses 2, used by 1

### Row 2

- [module `ikarita::skill::mark`](skill/mark.md) · The mark of the tool in a `SKILL.md` (15, "The header"): the key `<name>-version` inside `metadata`. · uses 2, used by 1
