---
type: Part
title: "module ikarita::commands::comment"
description: "`<name> comment` (37a): prints the comment of a pull request, in Markdown."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::comment`

# module `ikarita::commands::comment`

- Kind: module
- Code: [`src/commands/comment.rs`](../../../../../src/commands/comment.rs)

## What it does

> `<name> comment` (37a): prints the comment of a pull request, in Markdown. It writes no file, and it uses the network only with `--link` (D1048, D1122).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/comment.rs:8`](../../../../../src/commands/comment.rs#L8)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · path in the code · [`src/commands/comment.rs:52`](../../../../../src/commands/comment.rs#L52)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/comment.rs:9`](../../../../../src/commands/comment.rs#L9)
- [module `ikarita::code_tree`](../code_tree.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/comment.rs:13`](../../../../../src/commands/comment.rs#L13)
- [module `ikarita::commands::now`](now.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/comment.rs:11`](../../../../../src/commands/comment.rs#L11)
- [module `ikarita::commands::share`](share.md) · approximate · 2 relations of parts inside · [`src/commands/comment/link.rs:11`](../../../../../src/commands/comment/link.rs#L11)
- [module `ikarita::comment`](../comment.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/comment.rs:14`](../../../../../src/commands/comment.rs#L14)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line, path in the code · [`src/commands/comment.rs:15`](../../../../../src/commands/comment.rs#L15)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/comment.rs:16`](../../../../../src/commands/comment.rs#L16)
- [module `ikarita::history`](../history.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/commands/comment.rs:17`](../../../../../src/commands/comment.rs#L17)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/comment.rs:18`](../../../../../src/commands/comment.rs#L18)
- [module `ikarita::output`](../output.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/comment.rs:19`](../../../../../src/commands/comment.rs#L19)
- [module `ikarita::position`](../position.md) · approximate · 1 relation of a part inside · [`src/commands/comment/link.rs:16`](../../../../../src/commands/comment/link.rs#L16)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands/comment.rs:20`](../../../../../src/commands/comment.rs#L20)
- [module `ikarita::setup`](../setup.md) · approximate · 2 relations of parts inside · [`src/commands/comment/turn_on.rs:12`](../../../../../src/commands/comment/turn_on.rs#L12)
- [module `ikarita::sharing`](../sharing.md) · approximate · 3 relations of parts inside · [`src/commands/comment/link.rs:18`](../../../../../src/commands/comment/link.rs#L18)
- [module `ikarita::snapshot`](../snapshot.md) · approximate · `use` line · [`src/commands/comment.rs:21`](../../../../../src/commands/comment.rs#L21)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](../cli.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/cli.rs:15`](../../../../../src/cli.rs#L15)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 14 related parts outside and 20 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::comment::turn_on`](comment/turn_on.md) · `<name> comment --on` (37b): writes the CI job file that posts the comment on GitHub, with or without the link to the map (D1047, D1121). · uses 9, used by 1

### Row 2

- [module `ikarita::commands::comment::link`](comment/link.md) · The link of `comment --link` to the map (37a, D1121 to D1124): the shared map of the change for 7 days, or none; and the command that opens the map on the computer of the reader. · uses 10, used by 1
