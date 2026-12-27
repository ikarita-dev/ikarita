---
type: Part
title: "module ikarita::commands::open::browser"
description: "The browser (10c, \"The browser\"): `open` on macOS, `xdg-open` on Linux, with the absolute path of the page and no `#`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita`](../../../ikarita.md) › [module `ikarita::commands`](../../commands.md) › [module `ikarita::commands::open`](../open.md) › module `ikarita::commands::open::browser`

# module `ikarita::commands::open::browser`

- Kind: module
- Code: [`src/commands/open/browser.rs`](../../../../../../src/commands/open/browser.rs)

## What it does

> The browser (10c, "The browser"): `open` on macOS, `xdg-open` on
> Linux, with the absolute path of the page and no `#`. The program gets
> an empty standard input and its output goes nowhere; the tool waits at
> most 5 seconds and never stops it. With `CI` or `GITHUB_ACTIONS` set
> to `true`, the tool starts no program: a CI machine has no person at a
> browser (the rule of 11b for the hooks).

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../../../ikarita-exec.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands/open/browser.rs:12`](../../../../../../src/commands/open/browser.rs#L12)
- [module `ikarita::setup`](../../setup.md) · approximate · `use` line · [`src/commands/open/browser.rs:14`](../../../../../../src/commands/open/browser.rs#L14)

## Used by

- [module `ikarita::commands::open::background`](background.md) · approximate · `use` line · [`src/commands/open/background.rs:14`](../../../../../../src/commands/open/background.rs#L14)
- [module `ikarita::commands::open::served`](served.md) · approximate · `use` line · [`src/commands/open/served.rs:11`](../../../../../../src/commands/open/served.rs#L11)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec("crate ikarita-exec · library"):::outside
  crate__ikarita__commands__open__background["module background"]
  crate__ikarita__commands__open__browser["module browser"]:::this
  crate__ikarita__commands__open__served["module served"]
  crate__ikarita__setup["module setup"]:::outside
  crate__ikarita__commands__open__background -.-> crate__ikarita__commands__open__browser
  crate__ikarita__commands__open__browser -.-> crate__ikarita_exec
  crate__ikarita__commands__open__browser -.-> crate__ikarita__setup
  crate__ikarita__commands__open__served -.-> crate__ikarita__commands__open__browser
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
