---
type: Part
title: "module ikarita::messages"
description: "The messages of the commands `map` and `check` (10d): the common errors, the messages of map and check, and the usage errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::messages`

# module `ikarita::messages`

- Kind: module
- Code: [`src/messages.rs`](../../../../src/messages.rs)

## What it does

> The messages of the commands `map` and `check` (10d): the common
> errors, the messages of map and check, and the usage errors. Each text
> is the one of the table of 10d, with the name of the tool from its one
> definition.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · path in the code, and 1 relation of a part inside · [`src/messages.rs:131`](../../../../src/messages.rs#L131)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line, path in the code · [`src/messages.rs:8`](../../../../src/messages.rs#L8)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 4 relations of parts inside · [`src/messages.rs:9`](../../../../src/messages.rs#L9)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`src/messages.rs:11`](../../../../src/messages.rs#L11)
- [module `ikarita::version`](version.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/messages.rs:13`](../../../../src/messages.rs#L13)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/cli/args.rs:9`](../../../../src/cli/args.rs#L9)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 6 relations of parts inside · [`src/commands.rs:22`](../../../../src/commands.rs#L22)
- [module `ikarita::compare`](compare.md) · approximate · `use` line, path in the code · [`src/compare.rs:12`](../../../../src/compare.rs#L12)
- [module `ikarita::history`](history.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`src/history.rs:33`](../../../../src/history.rs#L33)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 4 relations of parts inside · [`src/hook.rs:16`](../../../../src/hook.rs#L16)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/output.rs:13`](../../../../src/output.rs#L13)
- [module `ikarita::position`](position.md) · approximate · `use` line · [`src/position.rs:6`](../../../../src/position.rs#L6)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/repository.rs:12`](../../../../src/repository.rs#L12)
- [module `ikarita::setup`](setup.md) · approximate · 4 relations of parts inside · [`src/setup/install.rs:19`](../../../../src/setup/install.rs#L19)
- [module `ikarita::skill`](skill.md) · approximate · `use` line, path in the code · [`src/skill.rs:15`](../../../../src/skill.rs#L15)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/write.rs:19`](../../../../src/write.rs#L19)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__errors["module errors"]:::outside
  subgraph crate__ikarita__messages ["module messages"]
    crate__ikarita__messages__freshness["module freshness"]
    crate__ikarita__messages__history["module history"]
    crate__ikarita__messages__open["module open"]
    crate__ikarita__messages__skill["module skill"]
    crate__ikarita__messages__usage["module usage"]
  end
  crate__ikarita__messages__freshness -.-> crate__ikarita_model
  crate__ikarita__messages__freshness -.-> crate__ikarita__errors
  crate__ikarita__messages__history -.-> crate__ikarita__errors
  crate__ikarita__messages__open -.-> crate__ikarita_core
  crate__ikarita__messages__open -.-> crate__ikarita_model
  crate__ikarita__messages__open -.-> crate__ikarita__errors
  crate__ikarita__messages__skill -.-> crate__ikarita_model
  crate__ikarita__messages__skill -.-> crate__ikarita__errors
  crate__ikarita__messages__usage -.-> crate__ikarita_model
  crate__ikarita__messages__usage -.-> crate__ikarita__errors
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::messages::freshness`](messages/freshness.md) · The messages of freshness (10d, "The messages of map and check" for the setup, "The messages of the hook"; 11a, 11b, 11c), with the name of the tool from its one definition. · uses 2, used by 0
- [module `ikarita::messages::history`](messages/history.md) · The messages of the change view (10d; 13a): `since-not-commit`, `look-not-recorded` and `compared-map-failed`. · uses 1, used by 0
- [module `ikarita::messages::open`](messages/open.md) · The messages of `open` (10d, "The messages of open"): `bad-position`, `no-cache-folder`, `out-is-folder` and `out-in-map-folder`. · uses 3, used by 0
- [module `ikarita::messages::skill`](messages/skill.md) · The messages of `skill` (10d, "The messages of skill"), and the note `skill-outdated` of `map` and `open`. · uses 2, used by 0
- [module `ikarita::messages::usage`](messages/usage.md) · The usage errors of the arguments (10a, "Options and usage errors"; 10d, "The common errors"): code `usage`, exit 2. · uses 2, used by 0
