---
type: Part
title: "module ikarita::commands::open::reasons"
description: "Gives the page of the local server the reasons of the changes: the commits since the compared point with the words of their messages, and the files that are not committed."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::reasons`

# module `ikarita::commands::open::reasons`

- Kind: module
- Code: [`src/commands/open/reasons.rs`](../../../../../../src/commands/open/reasons.rs)

## What it does

The description file:

> Gives the page of the local server the reasons of the changes: the commits since the compared point with the words of their messages, and the files that are not committed. No snapshot has them, so no shared map can hold a message.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 0db05fe. The code changed after this text.

The doc comment:

> The reasons of the changes for the page of the local server (36a): the
> commits since the compared point, with the words of their messages, and
> the files that are not committed.
>
> No snapshot has them, so no shared map and no page in a file can hold a
> message. The page asks for them after its first picture.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../../ikarita-core.md) · approximate · `use` line · [`src/commands/open/reasons.rs:8`](../../../../../../src/commands/open/reasons.rs#L8)
- [crate `ikarita-git`](../../../ikarita-git.md) · approximate · `use` line · [`src/commands/open/reasons.rs:9`](../../../../../../src/commands/open/reasons.rs#L9)
- [module `ikarita::commands::now`](../now.md) · approximate · `use` line · [`src/commands/open/reasons.rs:12`](../../../../../../src/commands/open/reasons.rs#L12)
- [module `ikarita::history`](../../history.md) · approximate · 1 relation of a part inside · [`src/commands/open/reasons.rs:13`](../../../../../../src/commands/open/reasons.rs#L13)
- [module `ikarita::unread_json`](../../unread_json.md) · approximate · `use` line · [`src/commands/open/reasons.rs:14`](../../../../../../src/commands/open/reasons.rs#L14)

## Used by

- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line · [`src/commands/open/served.rs:14`](../../../../../../src/commands/open/served.rs#L14)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_git("crate ikarita-git · library"):::outside
  crate__ikarita__commands__now["module now"]:::outside
  crate__ikarita__commands__open__reasons["module reasons"]:::this
  crate__ikarita__commands__open__served["module served"]
  crate__ikarita__history["module history"]:::outside
  crate__ikarita__unread_Ujson["module unread_json"]:::outside
  crate__ikarita__commands__open__reasons -.-> crate__ikarita_core
  crate__ikarita__commands__open__reasons -.-> crate__ikarita_git
  crate__ikarita__commands__open__reasons -.-> crate__ikarita__commands__now
  crate__ikarita__commands__open__reasons -.-> crate__ikarita__history
  crate__ikarita__commands__open__reasons -.-> crate__ikarita__unread_Ujson
  crate__ikarita__commands__open__served -.-> crate__ikarita__commands__open__reasons
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
