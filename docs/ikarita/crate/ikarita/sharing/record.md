---
type: Part
title: "module ikarita::sharing::record"
description: "The local record of the shares that this computer made (14c, \"The local record\"): `shares.json` in the data folder of the user, with the delete token of each share and never its key."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::sharing`](../sharing.md) › module `ikarita::sharing::record`

# module `ikarita::sharing::record`

- Kind: module
- Code: [`src/sharing/record.rs`](../../../../../src/sharing/record.rs)

## What it does

> The local record of the shares that this computer made (14c, "The
> local record"): `shares.json` in the data folder of the user, with the
> delete token of each share and never its key. Only the user can read
> it (folder 700, file 600). Each write takes an exclusive lock, reads,
> changes, writes a temporary file and renames it, so two commands at the
> same time lose no record; and removes the records that stopped.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/sharing/record.rs:13`](../../../../../src/sharing/record.rs#L13)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:14`](../../../../../src/sharing/record.rs#L14)
- [module `ikarita::history`](../history.md) · approximate · 1 relation of a part inside · [`src/sharing/record.rs:18`](../../../../../src/sharing/record.rs#L18)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/sharing/record.rs:19`](../../../../../src/sharing/record.rs#L19)
- [module `ikarita::sharing::address`](address.md) · approximate · `use` line, path in the code · [`src/sharing/record.rs:17`](../../../../../src/sharing/record.rs#L17)
- [module `ikarita::skill`](../skill.md) · approximate · `use` line · [`src/sharing/record.rs:20`](../../../../../src/sharing/record.rs#L20)
- [module `ikarita::write`](../write.md) · approximate · `use` line, path in the code · [`src/sharing/record.rs:21`](../../../../../src/sharing/record.rs#L21)

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 5 relations of parts inside · [`src/commands/comment/link.rs:18`](../../../../../src/commands/comment/link.rs#L18)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
