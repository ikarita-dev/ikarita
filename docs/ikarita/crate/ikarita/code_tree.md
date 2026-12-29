---
type: Part
title: "module ikarita::code_tree"
description: "Gives the files of the working folder or of a commit to the map, and the content of a picture only when something asks for it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::code_tree`

# module `ikarita::code_tree`

- Kind: module
- Code: [`src/code_tree.rs`](../../../../src/code_tree.rs)

## What it does

The description file:

> Gives the files of the working folder or of a commit to the map, and the content of a picture only when something asks for it. It holds the list of the endings that no reader reads.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 1e28fab. The code changed after this text.

The doc comment:

> One tree of the code that the tool makes a map of: the working folder,
> or the export of a commit or of an index (13a). An export has no content
> for the files that no reader reads (D971): this module gives it to the
> hash of the code of a part with a description. To compare two trees, the
> blob of git is enough, so nothing reads these files.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, path in the code · [`src/code_tree.rs:11`](../../../../src/code_tree.rs#L11)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line · [`src/code_tree.rs:12`](../../../../src/code_tree.rs#L12)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/code_tree.rs:13`](../../../../src/code_tree.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line · [`src/code_tree.rs:15`](../../../../src/code_tree.rs#L15)
- [module `ikarita::messages`](messages.md) · approximate · `use` line · [`src/code_tree.rs:16`](../../../../src/code_tree.rs#L16)
- [module `ikarita::replies`](replies.md) · approximate · `use` line, path in the code · [`src/code_tree.rs:17`](../../../../src/code_tree.rs#L17)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/code_tree.rs:18`](../../../../src/code_tree.rs#L18)

Indirect: 45 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 7 relations of parts inside · [`src/commands.rs:30`](../../../../src/commands.rs#L30)
- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, and 3 relations of parts inside · [`src/description_file.rs:21`](../../../../src/description_file.rs#L21)
- [module `ikarita::history`](history.md) · approximate · 2 relations of parts inside · [`src/history/addresses.rs:10`](../../../../src/history/addresses.rs#L10)
- [module `ikarita::hook`](hook.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:17`](../../../../src/hook/events.rs#L17)

Indirect: 25 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
