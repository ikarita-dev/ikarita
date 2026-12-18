---
type: Part
title: "module ikarita::hook::agents"
description: "The block of `AGENTS.md` in the hook (D340, 11a): `pre-commit` writes the block as `map` does, and puts the file into the index of the commit only when the file of the working folder was equal to the file of that index before the write."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::hook`](../hook.md) › module `ikarita::hook::agents`

# module `ikarita::hook::agents`

- Kind: module
- Code: [`src/hook/agents.rs`](../../../../../src/hook/agents.rs)

## What it does

> The block of `AGENTS.md` in the hook (D340, 11a): `pre-commit` writes
> the block as `map` does, and puts the file into the index of the
> commit only when the file of the working folder was equal to the file
> of that index before the write. So the hook never stages an edit of
> the person that is not staged; then it says what to commit. After
> `git commit <paths>`, `post-commit` gives the real index the file of
> `HEAD` when the two differ only by the block.

## Entry points and pages

None.

## Uses

- [crate `ikarita-git`](../../ikarita-git.md) · approximate · `use` line · [`src/hook/agents.rs:9`](../../../../../src/hook/agents.rs#L9)
- [module `ikarita::agents`](../agents.md) · approximate · `use` line, path in the code · [`src/hook/agents.rs:11`](../../../../../src/hook/agents.rs#L11)
- [module `ikarita::commands`](../commands.md) · approximate · `use` line · [`src/hook/agents.rs:12`](../../../../../src/hook/agents.rs#L12)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/hook/agents.rs:13`](../../../../../src/hook/agents.rs#L13)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/hook/agents.rs:14`](../../../../../src/hook/agents.rs#L14)
- [module `ikarita::settings`](../settings.md) · approximate · `use` line, path in the code · [`src/hook/agents.rs:15`](../../../../../src/hook/agents.rs#L15)

## Used by

- [module `ikarita::hook::events`](events.md) · approximate · `use` line · [`src/hook/events.rs:13`](../../../../../src/hook/events.rs#L13)
- [module `ikarita::hook::replace`](replace.md) · approximate · `use` line · [`src/hook/replace.rs:10`](../../../../../src/hook/replace.rs#L10)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
