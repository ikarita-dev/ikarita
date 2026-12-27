---
type: Part
title: "module ikarita::secret"
description: "The secret of the user (13a, \"The kept files\"; D1103): 32 random bytes in the cache folder of the user, outside of each repository."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::secret`

# module `ikarita::secret`

- Kind: module
- Code: [`src/secret.rs`](../../../../src/secret.rs)

## What it does

> The secret of the user (13a, "The kept files"; D1103): 32 random bytes in
> the cache folder of the user, outside of each repository. The tool signs
> with it what it keeps in a git folder, so it knows its own files from the
> ones that came with the folder of somebody else.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/secret.rs:13`](../../../../src/secret.rs#L13)
- [module `ikarita::place`](place.md) · approximate · `use` line, path in the code · [`src/secret.rs:17`](../../../../src/secret.rs#L17)
- [module `ikarita::skill`](skill.md) · approximate · `use` line · [`src/secret.rs:18`](../../../../src/secret.rs#L18)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/secret.rs:19`](../../../../src/secret.rs#L19)

Indirect: 47 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:18`](../../../../src/commands/open/page_file.rs#L18)
- [module `ikarita::history`](history.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/history.rs:41`](../../../../src/history.rs#L41)

Indirect: 23 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__commands["module commands"]
  crate__ikarita__history["module history"]
  crate__ikarita__place["module place"]
  crate__ikarita__secret["module secret"]:::this
  crate__ikarita__skill["module skill"]
  crate__ikarita__write["module write"]
  crate__ikarita__commands -.-> crate__ikarita__secret
  crate__ikarita__history -.-> crate__ikarita__secret
  crate__ikarita__secret -.-> crate__ikarita_model
  crate__ikarita__secret -.-> crate__ikarita__place
  crate__ikarita__secret -.-> crate__ikarita__skill
  crate__ikarita__secret -.-> crate__ikarita__write
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
