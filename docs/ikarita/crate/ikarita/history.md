---
type: Part
title: "module ikarita::history"
description: "The change view as a library (13a, 13b): what `open` and `share` read from the git history."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::history`

# module `ikarita::history`

- Kind: module
- Code: [`src/history.rs`](../../../../src/history.rs)

## What it does

> The change view as a library (13a, 13b): what `open` and `share` read
> from the git history. `History` holds git, the root of the worktree
> and the common git folder, and gives:
>
> - `uncommitted`: the changes that are not committed (13a, "Now");
> - `compared_point`: `--since`, else the default rule (13a);
> - `record_look`: the one function that records a look (13a);
> - `old_map`: the map of the compared commit, from its exported tree or
>   from the cache (13a);
> - `addresses`: the ways of the addresses at a commit (36b);
> - `ages`: the age of each description (13b);
> - `code_links`: the links to the code (12e);
> - `remove_old_folders`: the cleanup of the temporary folders (13a).
>
> `open` reads the history only through this module; `map`, `check` and
> the hook never read it (D69).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 4 relations of parts inside · [`src/history.rs:34`](../../../../src/history.rs#L34)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · path in the code · [`src/history.rs:87`](../../../../src/history.rs#L87)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line, and 12 relations of parts inside · [`src/history.rs:35`](../../../../src/history.rs#L35)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 8 relations of parts inside · [`src/history.rs:36`](../../../../src/history.rs#L36)
- [module `ikarita::code_tree`](code_tree.md) · approximate · 2 relations of parts inside · [`src/history/addresses.rs:10`](../../../../src/history/addresses.rs#L10)
- [module `ikarita::commands`](commands.md) · approximate · 2 relations of parts inside · [`src/history/addresses.rs:11`](../../../../src/history/addresses.rs#L11)
- [module `ikarita::comment_reader`](comment_reader.md) · approximate · 1 relation of a part inside · [`src/history/addresses.rs:12`](../../../../src/history/addresses.rs#L12)
- [module `ikarita::description_file`](description_file.md) · approximate · 1 relation of a part inside · [`src/history/addresses.rs:13`](../../../../src/history/addresses.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, and 3 relations of parts inside · [`src/history.rs:38`](../../../../src/history.rs#L38)
- [module `ikarita::guarded`](guarded.md) · approximate · 1 relation of a part inside · [`src/history/ages/calls.rs:11`](../../../../src/history/ages/calls.rs#L11)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/history.rs:39`](../../../../src/history.rs#L39)
- [module `ikarita::place`](place.md) · approximate · 1 relation of a part inside · [`src/history/kept.rs:16`](../../../../src/history/kept.rs#L16)
- [module `ikarita::replies`](replies.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/history.rs:40`](../../../../src/history.rs#L40)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/history.rs:41`](../../../../src/history.rs#L41)
- [module `ikarita::secret`](secret.md) · approximate · 1 relation of a part inside · [`src/history/kept.rs:17`](../../../../src/history/kept.rs#L17)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 1 relation of a part inside · [`src/history/links.rs:17`](../../../../src/history/links.rs#L17)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/history/kept.rs:18`](../../../../src/history/kept.rs#L18)

Indirect: 35 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](commands.md) · approximate · 15 relations of parts inside · [`src/commands/comment.rs:14`](../../../../src/commands/comment.rs#L14)
- [module `ikarita::description_file`](description_file.md) · approximate · 2 relations of parts inside · [`src/description_file/edit.rs:16`](../../../../src/description_file/edit.rs#L16)
- [module `ikarita::descriptions`](descriptions.md) · approximate · 1 relation of a part inside · [`src/descriptions.rs:22`](../../../../src/descriptions.rs#L22)
- [module `ikarita::leaving`](leaving.md) · approximate · 1 relation of a part inside · [`src/leaving.rs:14`](../../../../src/leaving.rs#L14)
- [module `ikarita::replies`](replies.md) · approximate · `use` line, path in the code · [`src/replies.rs:21`](../../../../src/replies.rs#L21)
- [module `ikarita::sharing`](sharing.md) · approximate · 2 relations of parts inside · [`src/sharing/answer.rs:9`](../../../../src/sharing/answer.rs#L9)
- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, and 1 relation of a part inside · [`src/snapshot.rs:21`](../../../../src/snapshot.rs#L21)

Indirect: 21 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 9 parts inside, 18 related parts outside and 53 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::history::addresses`](history/addresses.md) · The ways of the addresses at a commit (36b): the export of its tree, the readers of this tool on it, and the code of each function on a way. · uses 9, used by 0
- [module `ikarita::history::ages`](history/ages.md) · The age of each description (13b): when the description of a part last changed, and how many commits changed the part after that; the words of the card, and the data of a snapshot. · uses 7, used by 1
- [module `ikarita::history::links`](history/links.md) · The links to the code (12e, "A place in the code"): the two checked names of the remote `origin`, the base addresses `now` and `before`, and the files of the map of now that are not committed. · uses 3, used by 1
- [module `ikarita::history::point`](history/point.md) · The compared point (13a, "The compared point"): the default rule, `--since`, the words that the page shows, and the value `Compared` of a snapshot (14a). · uses 6, used by 0

### Row 2

- [module `ikarita::history::map_cache`](history/map_cache.md) · The cache of the map of a commit (13a, "The cache"): `<common>/<name>/cache/<tool version>/<commit>.json`, read only when it is valid and of this version, written with a rename, at most 50 files. · uses 5, used by 2
- [module `ikarita::history::old_map`](history/old_map.md) · The map of the compared point (13a, "The map of the compared point"): the export of the tree of the commit to a temporary folder, the readers of this tool on it, and the cache; and the cleanup of the temporary folders that a stopped process left. · uses 8, used by 2

### Row 3

- [module `ikarita::history::kept`](history/kept.md) · The files that the tool keeps in the git folder: the looks, the maps of commits and the ages (13a, "The files in the git folder"). · uses 5, used by 5
- [module `ikarita::history::looks`](history/looks.md) · The looks (13a, "The looks"): the file `<common>/<name>/looks`, which all worktrees of a clone share, its format, and the one function that records a look under a lock, so that two runs at the same time lose no look and never break the file. · uses 4, used by 2
- [module `ikarita::history::time`](history/time.md) · The times of the change view: seconds since 1970 in UTC, written as `YYYY-MM-DDTHH:MM:SSZ`, and the calendar date `YYYY-MM-DD` (13a, 13b, D141). · uses 0, used by 7
