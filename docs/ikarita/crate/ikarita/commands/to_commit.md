---
type: Part
title: "module ikarita::commands::to_commit"
description: "Suggests the git commands that commit the files of ikarita after a map, and never takes a file of the person."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::commands`](../commands.md) › module `ikarita::commands::to_commit`

# module `ikarita::commands::to_commit`

- Kind: module
- Code: [`src/commands/to_commit.rs`](../../../../../src/commands/to_commit.rs)

## What it does

The description file:

> Suggests the git commands that commit the files of ikarita after a map, and never takes a file of the person. When the map shows code that is not in a commit, it says to commit them together.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 6db8009. The code changed after this text.

The doc comment:

> The last lines of `map` (10b, line 4; D970): how to commit the files of
> the tool that wait for a commit. It is a suggestion to copy, and it
> never takes a file of the person. The map shows the working folder, so
> a commit of only the map is right only when the other changes are not
> in it (or when the hook makes the map of that commit); if not, the
> lines say to commit the map with the code.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/commands/to_commit.rs:11`](../../../../../src/commands/to_commit.rs#L11)
- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line, path in the code · [`src/commands/to_commit.rs:12`](../../../../../src/commands/to_commit.rs#L12)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/commands/to_commit.rs:13`](../../../../../src/commands/to_commit.rs#L13)
- [module `ikarita::agents`](../agents.md) · approximate · `use` line, path in the code · [`src/commands/to_commit.rs:16`](../../../../../src/commands/to_commit.rs#L16)
- [module `ikarita::code_tree`](../code_tree.md) · approximate · `use` line, path in the code · [`src/commands/to_commit.rs:17`](../../../../../src/commands/to_commit.rs#L17)
- [module `ikarita::description_file`](../description_file.md) · approximate · path in the code · [`src/commands/to_commit.rs:130`](../../../../../src/commands/to_commit.rs#L130)
- [module `ikarita::guarded`](../guarded.md) · approximate · `use` line · [`src/commands/to_commit.rs:18`](../../../../../src/commands/to_commit.rs#L18)
- [module `ikarita::ignored`](../ignored.md) · approximate · `use` line · [`src/commands/to_commit.rs:19`](../../../../../src/commands/to_commit.rs#L19)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/commands/to_commit.rs:20`](../../../../../src/commands/to_commit.rs#L20)
- [module `ikarita::setup`](../setup.md) · approximate · 2 relations of parts inside · [`src/commands/to_commit.rs:21`](../../../../../src/commands/to_commit.rs#L21)

## Used by

- [module `ikarita::commands::map`](map.md) · approximate · `use` line, path in the code · [`src/commands/map.rs:12`](../../../../../src/commands/map.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
