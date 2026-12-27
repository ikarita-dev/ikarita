---
type: Part
title: "module ikarita::commands::open::page_file"
description: "Where `open` writes the page (10c, \"The page file\" and \"--out\"): the cache folder of the user and the name of the page, the write with a temporary file and a rename, the cleanup of old pages, and the checks and the write of `--out`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::page_file`

# module `ikarita::commands::open::page_file`

- Kind: module
- Code: [`src/commands/open/page_file.rs`](../../../../../../src/commands/open/page_file.rs)

## What it does

> Where `open` writes the page (10c, "The page file" and "--out"): the
> cache folder of the user and the name of the page, the write with a
> temporary file and a rename, the cleanup of old pages, and the checks
> and the write of `--out`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../../ikarita-core.md) · approximate · `use` line · [`src/commands/open/page_file.rs:12`](../../../../../../src/commands/open/page_file.rs#L12)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/commands/open/page_file.rs:13`](../../../../../../src/commands/open/page_file.rs#L13)
- [module `ikarita::errors`](../../errors.md) · approximate · `use` line · [`src/commands/open/page_file.rs:16`](../../../../../../src/commands/open/page_file.rs#L16)
- [module `ikarita::messages`](../../messages.md) · approximate · `use` line · [`src/commands/open/page_file.rs:17`](../../../../../../src/commands/open/page_file.rs#L17)
- [module `ikarita::secret`](../../secret.md) · approximate · `use` line · [`src/commands/open/page_file.rs:18`](../../../../../../src/commands/open/page_file.rs#L18)
- [module `ikarita::write`](../../write.md) · approximate · `use` line, path in the code · [`src/commands/open/page_file.rs:19`](../../../../../../src/commands/open/page_file.rs#L19)

## Used by

- [module `ikarita::commands::open::running`](running.md) · approximate · `use` line · [`src/commands/open/running.rs:16`](../../../../../../src/commands/open/running.rs#L16)

Indirect: 4 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
