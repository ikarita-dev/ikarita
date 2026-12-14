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

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:13`](../../../../src/commands.rs#L13)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code · [`src/commands.rs:14`](../../../../src/commands.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands.rs:15`](../../../../src/commands.rs#L15)
- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:218`](../../../../src/commands/map.rs#L218)
- [module `ikarita::compare`](compare.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:12`](../../../../src/commands/check.rs#L12)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/commands.rs:18`](../../../../src/commands.rs#L18)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:19`](../../../../src/commands.rs#L19)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:20`](../../../../src/commands.rs#L20)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:21`](../../../../src/commands.rs#L21)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/commands.rs:78`](../../../../src/commands.rs#L78)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:22`](../../../../src/commands.rs#L22)
- [module `ikarita::setup`](setup.md) · approximate · 6 relations of parts inside · [`src/commands/check.rs:18`](../../../../src/commands/check.rs#L18)
- [module `ikarita::version`](version.md) · approximate · `use` line, and 2 relations of parts inside · [`src/commands.rs:23`](../../../../src/commands.rs#L23)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:26`](../../../../src/commands/map.rs#L26)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line, and 2 relations of parts inside · [`src/cli.rs:14`](../../../../src/cli.rs#L14)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 3 relations of parts inside · [`src/hook.rs:12`](../../../../src/hook.rs#L12)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 1 relation of a part inside · [`src/setup.rs:21`](../../../../src/setup.rs#L21)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 3 parts inside, 13 related parts outside and 33 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::check`](commands/check.md) · `<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing in the working folder. · uses 10, used by 1
- [module `ikarita::commands::map`](commands/map.md) · `<name> map` (10b): writes the committed map of the working folder in `docs/<name>/`, or with `--dry-run` only says what it would write. · uses 13, used by 1

### Row 2

- [module `ikarita::commands::first_map`](commands/first_map.md) · The parts of `map` that come with freshness (10b, steps 2, 8 and 9; 11b, 11c, 11d): the setup of the first map, the note `version-raised` with the change of the CI job file, and the repair of a conflict in the map folder. · uses 7, used by 2
