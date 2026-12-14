---
type: Part
title: "module ikarita::commands"
description: "The commands `map` and `check` (10b), and what they share: the map of the working folder, the version rule of the README, and the shapes of their JSON results (10d)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::commands`

# module `ikarita::commands`

- Kind: module
- Code: [`src/commands.rs`](../../../../src/commands.rs)

## What it does

> The commands `map` and `check` (10b), and what they share: the map of
> the working folder, the version rule of the README, and the shapes of
> their JSON results (10d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands.rs:13`](../../../../src/commands.rs#L13)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/commands.rs:14`](../../../../src/commands.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands.rs:15`](../../../../src/commands.rs#L15)
- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:181`](../../../../src/commands/map.rs#L181)
- [module `ikarita::compare`](compare.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:13`](../../../../src/commands/check.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands.rs:18`](../../../../src/commands.rs#L18)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:19`](../../../../src/commands.rs#L19)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:20`](../../../../src/commands.rs#L20)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:21`](../../../../src/commands.rs#L21)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/commands.rs:69`](../../../../src/commands.rs#L69)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands.rs:22`](../../../../src/commands.rs#L22)
- [module `ikarita::shown`](shown.md) · approximate · 1 relation of a part inside · [`src/commands/skill.rs:15`](../../../../src/commands/skill.rs#L15)
- [module `ikarita::skill`](skill.md) · approximate · 3 relations of parts inside · [`src/commands/map.rs:109`](../../../../src/commands/map.rs#L109)
- [module `ikarita::version`](version.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands.rs:23`](../../../../src/commands.rs#L23)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:23`](../../../../src/commands/map.rs#L23)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line, and 3 relations of parts inside · [`src/cli.rs:14`](../../../../src/cli.rs#L14)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 3 parts inside, 13 related parts outside and 30 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::check`](commands/check.md) · `<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing. · uses 9, used by 1
- [module `ikarita::commands::map`](commands/map.md) · `<name> map` (10b): writes the committed map of the working folder in `docs/<name>/`, or with `--dry-run` only says what it would write. · uses 12, used by 1
- [module `ikarita::commands::skill`](commands/skill.md) · `<name> skill` (15, 10c): installs the skill text that is inside the binary in each target, or prints it with `--print`. · uses 6, used by 1
