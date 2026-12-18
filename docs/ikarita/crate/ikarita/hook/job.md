---
type: Part
title: "module ikarita::hook::job"
description: "The CI job file in an index, when the hook raises the version of the map (11c, \"The versions\", row `hook`): the hook changes the line of the version in the blob of the index and never runs `git add` on the file, so an unstaged edit of the person stays unstaged."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::hook`](../hook.md) › module `ikarita::hook::job`

# module `ikarita::hook::job`

- Kind: module
- Code: [`src/hook/job.rs`](../../../../../src/hook/job.rs)

## What it does

> The CI job file in an index, when the hook raises the version of the
> map (11c, "The versions", row `hook`): the hook changes the line of the
> version in the blob of the index and never runs `git add` on the file,
> so an unstaged edit of the person stays unstaged. And the CI job file
> that the hook of a release build writes when it adopts a map of a
> build from source ("The builds").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/hook/job.rs:10`](../../../../../src/hook/job.rs#L10)
- [module `ikarita::errors`](../errors.md) · approximate · `use` line · [`src/hook/job.rs:12`](../../../../../src/hook/job.rs#L12)
- [module `ikarita::messages`](../messages.md) · approximate · `use` line · [`src/hook/job.rs:13`](../../../../../src/hook/job.rs#L13)
- [module `ikarita::output`](../output.md) · approximate · `use` line · [`src/hook/job.rs:14`](../../../../../src/hook/job.rs#L14)
- [module `ikarita::repository`](../repository.md) · approximate · `use` line · [`src/hook/job.rs:15`](../../../../../src/hook/job.rs#L15)
- [module `ikarita::setup`](../setup.md) · approximate · 1 relation of a part inside · [`src/hook/job.rs:16`](../../../../../src/hook/job.rs#L16)

## Used by

- [module `ikarita::hook::events`](events.md) · approximate · `use` line · [`src/hook/events.rs:15`](../../../../../src/hook/events.rs#L15)
- [module `ikarita::hook::replace`](replace.md) · approximate · `use` line · [`src/hook/replace.rs:13`](../../../../../src/hook/replace.rs#L13)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
