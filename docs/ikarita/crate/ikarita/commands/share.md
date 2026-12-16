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
- [crate `ikarita-share`](../../ikarita-share.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/share.rs:10`](../../../../../src/commands/share.rs#L10)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:13`](../../../../../src/commands/share.rs#L13)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/share.rs:14`](../../../../../src/commands/share.rs#L14)
- [module `ikarita::history`](../history.md) · approximate · 2 relations of parts inside · [`src/commands/share.rs:15`](../../../../../src/commands/share.rs#L15)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/share.rs:17`](../../../../../src/commands/share.rs#L17)
- [module `ikarita::output`](../output.md) · approximate · 2 relations of parts inside · [`src/commands/share/list.rs:13`](../../../../../src/commands/share/list.rs#L13)
- [module `ikarita::position`](../position.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:20`](../../../../../src/commands/share.rs#L20)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:21`](../../../../../src/commands/share.rs#L21)
- [module `ikarita::setup`](../setup.md) · approximate · `use` line, path in the code · [`src/commands/share.rs:22`](../../../../../src/commands/share.rs#L22)
- [module `ikarita::sharing`](../sharing.md) · approximate · `use` line, and 6 relations of parts inside · [`src/commands/share.rs:27`](../../../../../src/commands/share.rs#L27)
- [module `ikarita::shown`](../shown.md) · approximate · 2 relations of parts inside · [`src/commands/share/list.rs:15`](../../../../../src/commands/share/list.rs#L15)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/share.rs:28`](../../../../../src/commands/share.rs#L28)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/cli.rs:15`](../../../../../src/cli.rs#L15)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 2 parts inside, 9 related parts outside and 13 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::share::list`](share/list.md) · `<name> share --list` (14c): the shares of the record that did not stop, the newest first, one line each. · uses 7, used by 1

### Row 2

- [module `ikarita::commands::share::result`](share/result.md) · The result of `share` (14c, "The output"): five lines of text, or one JSON document. · uses 5, used by 1
