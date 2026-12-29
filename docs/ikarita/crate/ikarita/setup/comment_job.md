---
type: Part
title: "module ikarita::setup::comment_job"
description: "The CI job file of the comment (37a, 37b): `comment --on` writes it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::comment_job`

# module `ikarita::setup::comment_job`

- Kind: module
- Code: [`src/setup/comment_job.rs`](../../../../../src/setup/comment_job.rs)

## What it does

> The CI job file of the comment (37a, 37b): `comment --on` writes it. One
> job reads the code of the pull request and has no right to write; the
> other one has the token that writes, and it never sees the code (D1056).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/comment_job.rs:8`](../../../../../src/setup/comment_job.rs#L8)
- [module `ikarita::comment`](../comment.md) · approximate · `use` line · [`src/setup/comment_job.rs:13`](../../../../../src/setup/comment_job.rs#L13)
- [module `ikarita::guarded`](../guarded.md) · approximate · `use` line · [`src/setup/comment_job.rs:14`](../../../../../src/setup/comment_job.rs#L14)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/setup/comment_job.rs:11`](../../../../../src/setup/comment_job.rs#L11)
- [module `ikarita::setup::safe_write`](safe_write.md) · approximate · `use` line · [`src/setup/comment_job.rs:12`](../../../../../src/setup/comment_job.rs#L12)
- [module `ikarita::sharing`](../sharing.md) · approximate · 1 relation of a part inside · [`src/setup/comment_job.rs:15`](../../../../../src/setup/comment_job.rs#L15)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita::commands`](../commands.md) · approximate · 2 relations of parts inside · [`src/commands/comment/turn_on.rs:13`](../../../../../src/commands/comment/turn_on.rs#L13)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line, path in the code · [`src/setup/ci_job.rs:16`](../../../../../src/setup/ci_job.rs#L16)

Indirect: 9 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
