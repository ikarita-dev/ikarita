---
type: Part
title: "module ikarita::commands::open::next_map"
description: "The map that the next `open` compares with (13a, D1107): the look of this page is at `HEAD`, so after a commit the next page compares with this commit."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::next_map`

# module `ikarita::commands::open::next_map`

- Kind: module
- Code: [`src/commands/open/next_map.rs`](../../../../../../src/commands/open/next_map.rs)

## What it does

> The map that the next `open` compares with (13a, D1107): the look of this
> page is at `HEAD`, so after a commit the next page compares with this
> commit. While the person reads the page, the local server makes this map
> in a run of the tool of its own, and keeps it.
>
> The run is for later, so it is in the way of nothing: it has a low priority
> and half of the parse children, it stops when the server ends or when a
> request needs the readers, and it prints nothing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/commands/open/next_map.rs:15`](../../../../../../src/commands/open/next_map.rs#L15)
- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line · [`src/commands/open/next_map.rs:17`](../../../../../../src/commands/open/next_map.rs#L17)
- [module `ikarita::history`](../../history.md) · approximate · `use` line, path in the code · [`src/commands/open/next_map.rs:18`](../../../../../../src/commands/open/next_map.rs#L18)
- [module `ikarita::parse_child`](../../parse_child.md) · approximate · path in the code · [`src/commands/open/next_map.rs:100`](../../../../../../src/commands/open/next_map.rs#L100)
- [module `ikarita::repository`](../../repository.md) · approximate · `use` line, path in the code · [`src/commands/open/next_map.rs:19`](../../../../../../src/commands/open/next_map.rs#L19)
- [module `ikarita::write`](../../write.md) · approximate · path in the code · [`src/commands/open/next_map.rs:126`](../../../../../../src/commands/open/next_map.rs#L126)

Indirect: 16 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](../../binary-ikarita.md) · approximate · path in the code · [`src/main.rs:21`](../../../../../../src/main.rs#L21)
- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line, path in the code · [`src/commands/open/served.rs:13`](../../../../../../src/commands/open/served.rs#L13)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
