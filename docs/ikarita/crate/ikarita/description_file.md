---
type: Part
title: "module ikarita::description_file"
description: "The description files of `docs/<name>/descriptions/` (29a, D513): descriptions of parts outside the code files, with who wrote each text, when, and for which code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::description_file`

# module `ikarita::description_file`

- Kind: module
- Code: [`src/description_file.rs`](../../../../src/description_file.rs)

## What it does

> The description files of `docs/<name>/descriptions/` (29a, D513): descriptions of parts outside the code files, with who wrote each text, when, and for which code. This module reads and writes them, finds the entry of a part, and moves an entry with its part.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 5 relations of parts inside · [`src/description_file.rs:18`](../../../../src/description_file.rs#L18)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 3 relations of parts inside · [`src/description_file/edit.rs:7`](../../../../src/description_file/edit.rs#L7)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 7 relations of parts inside · [`src/description_file.rs:19`](../../../../src/description_file.rs#L19)
- [module `ikarita::code_tree`](code_tree.md) · approximate · `use` line, and 3 relations of parts inside · [`src/description_file.rs:21`](../../../../src/description_file.rs#L21)
- [module `ikarita::commands`](commands.md) · approximate · 3 relations of parts inside · [`src/description_file/edit.rs:13`](../../../../src/description_file/edit.rs#L13)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/description_file.rs:22`](../../../../src/description_file.rs#L22)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/description_file.rs:23`](../../../../src/description_file.rs#L23)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/description_file.rs:24`](../../../../src/description_file.rs#L24)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line, and 1 relation of a part inside · [`src/description_file.rs:25`](../../../../src/description_file.rs#L25)
- [module `ikarita::history`](history.md) · approximate · 2 relations of parts inside · [`src/description_file/edit.rs:16`](../../../../src/description_file/edit.rs#L16)
- [module `ikarita::ignored`](ignored.md) · approximate · 1 relation of a part inside · [`src/description_file/keep.rs:17`](../../../../src/description_file/keep.rs#L17)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 3 relations of parts inside · [`src/description_file.rs:26`](../../../../src/description_file.rs#L26)
- [module `ikarita::output`](output.md) · approximate · 1 relation of a part inside · [`src/description_file/keep.rs:22`](../../../../src/description_file/keep.rs#L22)
- [module `ikarita::place`](place.md) · approximate · `use` line, path in the code · [`src/description_file.rs:27`](../../../../src/description_file.rs#L27)
- [module `ikarita::repository`](repository.md) · approximate · 3 relations of parts inside · [`src/description_file/edit.rs:18`](../../../../src/description_file/edit.rs#L18)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/description_file.rs:28`](../../../../src/description_file.rs#L28)
- [module `ikarita::shown`](shown.md) · approximate · path in the code · [`src/description_file.rs:72`](../../../../src/description_file.rs#L72)
- [module `ikarita::version`](version.md) · approximate · 2 relations of parts inside · [`src/description_file/keep.rs:24`](../../../../src/description_file/keep.rs#L24)

Indirect: 34 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · `use` line, path in the code, and 8 relations of parts inside · [`src/commands.rs:31`](../../../../src/commands.rs#L31)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/descriptions.rs:21`](../../../../src/descriptions.rs#L21)
- [module `ikarita::folder`](folder.md) · approximate · path in the code · [`src/folder.rs:164`](../../../../src/folder.rs#L164)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/addresses.rs:13`](../../../../src/history/addresses.rs#L13)
- [module `ikarita::hook`](hook.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:21`](../../../../src/hook/events.rs#L21)
- [module `ikarita::serve`](serve.md) · approximate · 2 relations of parts inside · [`src/serve/describe.rs:17`](../../../../src/serve/describe.rs#L17)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 16 related parts outside and 45 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::description_file::edit`](description_file/edit.md) · The change of one entry in the working folder (29b, "The command"; 29c, "Save"): the map of the working folder, the hash of the code, the writer and the time, and the write of the one file. · uses 11, used by 0
- [module `ikarita::description_file::keep`](description_file/keep.md) · The entries at `map` and at the hook (29a, "Moves and removals"): the map of a tree with each entry at its part, the notes of what moved, and the description files written into the working folder and the index of the commit. · uses 14, used by 2
- [module `ikarita::description_file::moves`](description_file/moves.md) · The move of an entry with its part (29a, "Moves and removals"; D522, D549): when git renames the file of a part, or an App gets a new name in its manifest, the entry goes to the new stable name; the entry of a part that the change removes goes. · uses 1, used by 0
- [module `ikarita::description_file::part`](description_file/part.md) · The part that a person or an agent names (29b, `<part>`): a stable name, or a path from the root of the repository. · uses 2, used by 0

### Row 2

- [module `ikarita::description_file::conflict`](description_file/conflict.md) · Finds the conflict marks of git in the files of a repository, because a file with them can hide parts of the map. · uses 1, used by 1
- [module `ikarita::description_file::format`](description_file/format.md) · The written form of a description file (29a, "The written form and the round trip"; D514): TOML that the tool reads, and writes in one form only, so that a write of a read gives the same bytes. · uses 4, used by 1
- [module `ikarita::description_file::renew`](description_file/renew.md) · Keeps a description current when only the version of ikarita changed. · uses 10, used by 1
