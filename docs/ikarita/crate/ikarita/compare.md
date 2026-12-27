---
type: Part
title: "module ikarita::compare"
description: "The map files against the folder (09a, \"The safety rule\"; 10b): the action of each file for `map`, with the checks 1 and 2 of the safety rule, and the group of each file for `check`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::compare`

# module `ikarita::compare`

- Kind: module
- Code: [`src/compare.rs`](../../../../src/compare.rs)

## What it does

> The map files against the folder (09a, "The safety rule"; 10b): the
> action of each file for `map`, with the checks 1 and 2 of the safety
> rule, and the group of each file for `check`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/compare.rs:9`](../../../../src/compare.rs#L9)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code · [`src/compare.rs:11`](../../../../src/compare.rs#L11)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line · [`src/compare.rs:12`](../../../../src/compare.rs#L12)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code · [`src/compare.rs:13`](../../../../src/compare.rs#L13)

Indirect: 45 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:17`](../../../../src/commands/check.rs#L17)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/hook.rs:16`](../../../../src/hook.rs#L16)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/write.rs:16`](../../../../src/write.rs#L16)

Indirect: 21 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__compare["module compare"]:::this
  crate__ikarita__folder["module folder"]
  crate__ikarita__guarded["module guarded"]
  crate__ikarita__hook["module hook"]
  crate__ikarita__messages["module messages"]
  crate__ikarita__write["module write"]
  crate__ikarita__commands -.-> crate__ikarita__compare
  crate__ikarita__compare -.-> crate__ikarita_core
  crate__ikarita__compare -.-> crate__ikarita__folder
  crate__ikarita__compare -.-> crate__ikarita__guarded
  crate__ikarita__compare -.-> crate__ikarita__messages
  crate__ikarita__hook -.-> crate__ikarita__compare
  crate__ikarita__write -.-> crate__ikarita__compare
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita__compare ["module compare"]
    crate__ikarita__compare__same_Ufolder["module same_folder"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::compare::same_folder`](compare/same_folder.md) · Two paths of the repository that differ only in the letter case, compared by the entry on the disk, not by the bytes: a gitlink of the index against a map folder (09a, the safety rule, step 1), and a file of the tree against a map file (10b, step 5). · uses 0, used by 0
