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

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 5 relations of parts inside · [`src/commands.rs:15`](../../../../src/commands.rs#L15)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:16`](../../../../src/commands.rs#L16)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 1 relation of a part inside · [`src/commands/open.rs:188`](../../../../src/commands/open.rs#L188)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`src/commands.rs:17`](../../../../src/commands.rs#L17)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`src/commands/open.rs:104`](../../../../src/commands/open.rs#L104)
- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:237`](../../../../src/commands/map.rs#L237)
- [module `ikarita::compare`](compare.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:13`](../../../../src/commands/check.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`src/commands.rs:20`](../../../../src/commands.rs#L20)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:21`](../../../../src/commands.rs#L21)
- [module `ikarita::history`](history.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:15`](../../../../src/commands/open.rs#L15)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 6 relations of parts inside · [`src/commands.rs:22`](../../../../src/commands.rs#L22)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 5 relations of parts inside · [`src/commands.rs:23`](../../../../src/commands.rs#L23)
- [module `ikarita::position`](position.md) · approximate · 1 relation of a part inside · [`src/commands/open.rs:17`](../../../../src/commands/open.rs#L17)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/commands.rs:113`](../../../../src/commands.rs#L113)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands.rs:24`](../../../../src/commands.rs#L24)
- [module `ikarita::setup`](setup.md) · approximate · 8 relations of parts inside · [`src/commands/check.rs:19`](../../../../src/commands/check.rs#L19)
- [module `ikarita::shown`](shown.md) · approximate · 2 relations of parts inside · [`src/commands/open/result.rs:11`](../../../../src/commands/open/result.rs#L11)
- [module `ikarita::skill`](skill.md) · approximate · 5 relations of parts inside · [`src/commands/map.rs:146`](../../../../src/commands/map.rs#L146)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 2 relations of parts inside · [`src/commands/open.rs:20`](../../../../src/commands/open.rs#L20)
- [module `ikarita::version`](version.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands.rs:26`](../../../../src/commands.rs#L26)
- [module `ikarita::write`](write.md) · approximate · 2 relations of parts inside · [`src/commands/map.rs:26`](../../../../src/commands/map.rs#L26)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line, and 4 relations of parts inside · [`src/cli.rs:15`](../../../../src/cli.rs#L15)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/old_map.rs:17`](../../../../src/history/old_map.rs#L17)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 5 relations of parts inside · [`src/hook.rs:14`](../../../../src/hook.rs#L14)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 1 relation of a part inside · [`src/setup.rs:25`](../../../../src/setup.rs#L25)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 5 parts inside, 21 related parts outside and 58 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::check`](commands/check.md) · `<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing in the working folder. · uses 10, used by 1
- [module `ikarita::commands::map`](commands/map.md) · `<name> map` (10b): writes the committed map of the working folder in `docs/<name>/`, or with `--dry-run` only says what it would write. · uses 14, used by 1
- [module `ikarita::commands::open`](commands/open.md) · `<name> open` (10c): writes the interactive page of the working folder, with the changes that are not committed, as one file, and opens it in the browser (D61, D89). · uses 16, used by 1
- [module `ikarita::commands::skill`](commands/skill.md) · `<name> skill` (15, 10c): installs the skill text that is inside the binary in each target, or prints it with `--print`. · uses 6, used by 1

### Row 2

- [module `ikarita::commands::first_map`](commands/first_map.md) · The parts of `map` that come with freshness (10b, steps 2, 8 and 9; 11b, 11c, 11d): the setup of the first map, the note `version-raised` with the change of the CI job file, and the repair of a conflict in the map folder. · uses 7, used by 2
