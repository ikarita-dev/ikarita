---
type: Part
title: "module ikarita::write"
description: "The writing of the map folder (09a, the steps 3, 4 and 6 of the safety rule; 10a, \"No partial map\"): the new bytes of each map file go to a temporary file in the same folder first; when each of them is written, the tool renames them, deletes the old files, and removes the empty folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::write`

# module `ikarita::write`

- Kind: module
- Code: [`src/write.rs`](../../../../src/write.rs)

## What it does

> The writing of the map folder (09a, the steps 3, 4 and 6 of the safety
> rule; 10a, "No partial map"): the new bytes of each map file go to a
> temporary file in the same folder first; when each of them is written,
> the tool renames them, deletes the old files, and removes the empty
> folders. A signal during the writing deletes the temporary files
> (`stop`).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/write.rs:13`](../../../../src/write.rs#L13)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · path in the code · [`src/write.rs:50`](../../../../src/write.rs#L50)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/write.rs:14`](../../../../src/write.rs#L14)
- [module `ikarita::compare`](compare.md) · approximate · `use` line · [`src/write.rs:16`](../../../../src/write.rs#L16)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/write.rs:17`](../../../../src/write.rs#L17)
- [module `ikarita::folder`](folder.md) · approximate · `use` line · [`src/write.rs:18`](../../../../src/write.rs#L18)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/write.rs:19`](../../../../src/write.rs#L19)
- [module `ikarita::place`](place.md) · approximate · `use` line, path in the code · [`src/write.rs:20`](../../../../src/write.rs#L20)

Indirect: 44 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 4 relations of parts inside · [`src/commands/map.rs:32`](../../../../src/commands/map.rs#L32)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/kept.rs:18`](../../../../src/history/kept.rs#L18)
- [module `ikarita::hook`](hook.md) · approximate · 1 relation of a part inside · [`src/hook/folder.rs:16`](../../../../src/hook/folder.rs#L16)
- [module `ikarita::secret`](secret.md) · approximate · `use` line · [`src/secret.rs:19`](../../../../src/secret.rs#L19)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/setup/safe_write.rs:14`](../../../../src/setup/safe_write.rs#L14)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:21`](../../../../src/sharing/record.rs#L21)
- [module `ikarita::skill`](skill.md) · approximate · 1 relation of a part inside · [`src/skill/install.rs:12`](../../../../src/skill/install.rs#L12)

Indirect: 22 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita__write ["module write"]
    crate__ikarita__write__temporary["module temporary"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::write::temporary`](write/temporary.md) · A temporary file of the tool outside the map folder (the skill, 15; the page of `open`, 10c): written and synced, then given its path by a hard link that never replaces a file, or by a rename. · uses 0, used by 0
