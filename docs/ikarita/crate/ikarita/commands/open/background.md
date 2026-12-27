---
type: Part
title: "module ikarita::commands::open::background"
description: "`open` for an agent or a script (23c, D1021): the command starts the tool again, the second run serves the page and continues, and the command returns."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::background`

# module `ikarita::commands::open::background`

- Kind: module
- Code: [`src/commands/open/background.rs`](../../../../../../src/commands/open/background.rs)

## What it does

> `open` for an agent or a script (23c, D1021): the command starts the tool
> again, the second run serves the page and continues, and the command
> returns. The page of the browser then has the same parts as in a terminal.
> With no server or no browser, the page is a file and nothing continues.

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/commands/open/background.rs:11`](../../../../../../src/commands/open/background.rs#L11)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`src/commands/open/background.rs:12`](../../../../../../src/commands/open/background.rs#L12)
- [module `ikarita::commands::open::browser`](browser.md) · approximate · `use` line · [`src/commands/open/background.rs:14`](../../../../../../src/commands/open/background.rs#L14)
- [module `ikarita::commands::open::running`](running.md) · approximate · `use` line · [`src/commands/open/background.rs:15`](../../../../../../src/commands/open/background.rs#L15)
- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line · [`src/commands/open/background.rs:16`](../../../../../../src/commands/open/background.rs#L16)
- [module `ikarita::parse_child`](../../parse_child.md) · approximate · path in the code · [`src/commands/open/background.rs:48`](../../../../../../src/commands/open/background.rs#L48)
- [module `ikarita::serve`](../../serve.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands/open/background.rs:20`](../../../../../../src/commands/open/background.rs#L20)
- [module `ikarita::setup`](../../setup.md) · approximate · `use` line · [`src/commands/open/background.rs:21`](../../../../../../src/commands/open/background.rs#L21)
- [module `ikarita::write`](../../write.md) · approximate · path in the code · [`src/commands/open/background.rs:115`](../../../../../../src/commands/open/background.rs#L115)

Indirect: 17 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](../../binary-ikarita.md) · approximate · path in the code · [`src/main.rs:25`](../../../../../../src/main.rs#L25)
- [module `ikarita::cli`](../../cli.md) · approximate · `use` line · [`src/cli.rs:17`](../../../../../../src/cli.rs#L17)
- [module `ikarita::commands::open::result`](result.md) · approximate · `use` line · [`src/commands/open/result.rs:8`](../../../../../../src/commands/open/result.rs#L8)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
