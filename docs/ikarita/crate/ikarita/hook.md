---
type: Part
title: "module ikarita::hook"
description: "`<name> hook <event>` (10c, 11a): only for the hook scripts of the tool and the lines that a repository with its own folder of hooks adds (D121)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::hook`

# module `ikarita::hook`

- Kind: module
- Code: [`src/hook.rs`](../../../../src/hook.rs)

## What it does

> `<name> hook <event>` (10c, 11a): only for the hook scripts of the
> tool and the lines that a repository with its own folder of hooks adds
> (D121). It makes the map of the commit that git makes, and replaces a
> merge commit or one cherry-pick or one revert (D120). It always exits
> 0, never stops a commit (D73), and prints at most one failure line.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · 2 relations of parts inside · [`src/hook/folder.rs:7`](../../../../src/hook/folder.rs#L7)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 3 relations of parts inside · [`src/hook/agents.rs:9`](../../../../src/hook/agents.rs#L9)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · 4 relations of parts inside · [`src/hook/events.rs:11`](../../../../src/hook/events.rs#L11)
- [module `ikarita::agents`](agents.md) · approximate · 1 relation of a part inside · [`src/hook/agents.rs:11`](../../../../src/hook/agents.rs#L11)
- [module `ikarita::code_tree`](code_tree.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:17`](../../../../src/hook/events.rs#L17)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 6 relations of parts inside · [`src/hook.rs:15`](../../../../src/hook.rs#L15)
- [module `ikarita::compare`](compare.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/hook.rs:16`](../../../../src/hook.rs#L16)
- [module `ikarita::defects`](defects.md) · approximate · `use` line · [`src/hook.rs:17`](../../../../src/hook.rs#L17)
- [module `ikarita::description_file`](description_file.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:21`](../../../../src/hook/events.rs#L21)
- [module `ikarita::descriptions`](descriptions.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:22`](../../../../src/hook/events.rs#L22)
- [module `ikarita::errors`](errors.md) · approximate · 4 relations of parts inside · [`src/hook/events.rs:23`](../../../../src/hook/events.rs#L23)
- [module `ikarita::folder`](folder.md) · approximate · 1 relation of a part inside · [`src/hook/folder.rs:13`](../../../../src/hook/folder.rs#L13)
- [module `ikarita::guarded`](guarded.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:24`](../../../../src/hook/events.rs#L24)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 5 relations of parts inside · [`src/hook.rs:18`](../../../../src/hook.rs#L18)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 1 relation of a part inside · [`src/hook.rs:19`](../../../../src/hook.rs#L19)
- [module `ikarita::repository`](repository.md) · approximate · 5 relations of parts inside · [`src/hook/agents.rs:14`](../../../../src/hook/agents.rs#L14)
- [module `ikarita::setup`](setup.md) · approximate · 4 relations of parts inside · [`src/hook/events.rs:28`](../../../../src/hook/events.rs#L28)
- [module `ikarita::version`](version.md) · approximate · 2 relations of parts inside · [`src/hook/events.rs:29`](../../../../src/hook/events.rs#L29)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/hook/folder.rs:16`](../../../../src/hook/folder.rs#L16)

Indirect: 33 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line · [`src/cli.rs:22`](../../../../src/cli.rs#L22)

Indirect: 27 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 5 parts inside, 18 related parts outside and 52 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::hook::events`](hook/events.md) · The four events of the hook (11a): the start of each event and the map of the index (`pre-commit`, `pre-merge-commit`). · uses 17, used by 1

### Row 2

- [module `ikarita::hook::agents`](hook/agents.md) · The block of `AGENTS.md` in the hook (D340, 11a): `pre-commit` writes the block as `map` does, and puts the file into the index of the commit only when the file of the working folder was equal to the file of that index before the write. · uses 5, used by 2
- [module `ikarita::hook::folder`](hook/folder.md) · The map of a tree written into the map folder of the working folder, for the hook (11a, "The map of the index", step 4): the safety rule of 09a, with the files of the index as the files of the folder. · uses 9, used by 2
- [module `ikarita::hook::job`](hook/job.md) · The CI job file in an index, when the hook raises the version of the map (11c, "The versions", row `hook`): the hook changes the line of the version in the blob of the index and never runs `git add` on the file, so an unstaged edit of the person stays unstaged. · uses 6, used by 2
- [module `ikarita::hook::replace`](hook/replace.md) · The replacement of a merge commit (`post-merge`) and of one cherry-pick or one revert (`post-commit`), D120 (11a). · uses 15, used by 1
