---
type: Part
title: "module ikarita::setup::safe_write"
description: "The writing of a file of the setup (11b, 11c): the new bytes go to a temporary file in the same folder, get their mode, and are renamed onto the file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::setup`](../setup.md) › module `ikarita::setup::safe_write`

# module `ikarita::setup::safe_write`

- Kind: module
- Code: [`src/setup/safe_write.rs`](../../../../../src/setup/safe_write.rs)

## What it does

> The writing of a file of the setup (11b, 11c): the new bytes go to a
> temporary file in the same folder, get their mode, and are renamed onto
> the file. The tool never writes through a symbolic link: each folder on
> the way inside the root is a real folder, or does not exist yet.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/setup/safe_write.rs:11`](../../../../../src/setup/safe_write.rs#L11)
- [module `ikarita::place`](../place.md) · approximate · `use` line, path in the code · [`src/setup/safe_write.rs:13`](../../../../../src/setup/safe_write.rs#L13)
- [module `ikarita::write`](../write.md) · approximate · `use` line · [`src/setup/safe_write.rs:14`](../../../../../src/setup/safe_write.rs#L14)

## Used by

- [module `ikarita::agents`](../agents.md) · approximate · `use` line · [`src/agents.rs:27`](../../../../../src/agents.rs#L27)
- [module `ikarita::description_file`](../description_file.md) · approximate · `use` line · [`src/description_file.rs:28`](../../../../../src/description_file.rs#L28)
- [module `ikarita::hook`](../hook.md) · approximate · 1 relation of a part inside · [`src/hook/events.rs:27`](../../../../../src/hook/events.rs#L27)
- [module `ikarita::setup::ci_job`](ci_job.md) · approximate · `use` line · [`src/setup/ci_job.rs:14`](../../../../../src/setup/ci_job.rs#L14)
- [module `ikarita::setup::comment_job`](comment_job.md) · approximate · `use` line · [`src/setup/comment_job.rs:12`](../../../../../src/setup/comment_job.rs#L12)
- [module `ikarita::setup::install`](install.md) · approximate · `use` line · [`src/setup/install.rs:19`](../../../../../src/setup/install.rs#L19)

Indirect: 8 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
