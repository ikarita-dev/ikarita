---
type: Part
title: "module ikarita::commands::share"
description: "`<name> share` (14c, 10c): makes the snapshot of now with the code of `open`, locks it on this computer, sends the locked bytes to the share service, records the delete token, and prints the link with the key after `#`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::share`

# module `ikarita::commands::share`

- Kind: module
- Code: [`src/commands/share.rs`](../../../../../src/commands/share.rs)

## What it does

> `<name> share` (14c, 10c): makes the snapshot of now with the code of
> `open`, locks it on this computer, sends the locked bytes to the share
> service, records the delete token, and prints the link with the key
> after `#`. `share --list` lists the record.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 1 relation of a part inside · [`src/commands/share/result.rs:4`](../../../../../src/commands/share/result.rs#L4)
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · 3 relations of parts inside · [`src/commands/share.rs:10`](../../../../../src/commands/share.rs#L10)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/share.rs:13`](../../../../../src/commands/share.rs#L13)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/share.rs:14`](../../../../../src/commands/share.rs#L14)
- [module `ikarita::history`](../history.md) · approximate · 2 relations of parts inside · [`src/commands/share/list.rs:11`](../../../../../src/commands/share/list.rs#L11)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/share.rs:15`](../../../../../src/commands/share.rs#L15)
- [module `ikarita::output`](../output.md) · approximate · 2 relations of parts inside · [`src/commands/share/list.rs:13`](../../../../../src/commands/share/list.rs#L13)
- [module `ikarita::position`](../position.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:16`](../../../../../src/commands/share.rs#L16)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:17`](../../../../../src/commands/share.rs#L17)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:18`](../../../../../src/commands/share.rs#L18)
- [module `ikarita::sharing`](../sharing.md) · approximate · 9 relations of parts inside · [`src/commands/share.rs:19`](../../../../../src/commands/share.rs#L19)
- [module `ikarita::shown`](../shown.md) · approximate · 2 relations of parts inside · [`src/commands/share/list.rs:15`](../../../../../src/commands/share/list.rs#L15)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · 2 relations of parts inside · [`src/commands/share/result.rs:11`](../../../../../src/commands/share/result.rs#L11)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/cli.rs:18`](../../../../../src/cli.rs#L18)
- [module `ikarita::commands::comment`](comment.md) · approximate · 2 relations of parts inside · [`src/commands/comment/link.rs:11`](../../../../../src/commands/comment/link.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 12 related parts outside and 21 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::share::list`](share/list.md) · `<name> share --list` (14c): the shares of the record that did not stop, the newest first, one line each. · uses 7, used by 1
- [module `ikarita::commands::share::send`](share/send.md) · The steps 4 to 9 of `share` (14c): the lock, the delete token, the request, the record of the token and the link. · uses 7, used by 1

### Row 2

- [module `ikarita::commands::share::result`](share/result.md) · The result of `share` (14c, "The output"): five lines of text, or one JSON document. · uses 5, used by 1
