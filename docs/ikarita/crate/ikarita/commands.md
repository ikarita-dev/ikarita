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

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 5 relations of parts inside · [`src/commands.rs:19`](../../../../src/commands.rs#L19)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:20`](../../../../src/commands.rs#L20)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 7 relations of parts inside · [`src/commands.rs:21`](../../../../src/commands.rs#L21)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 3 relations of parts inside · [`src/commands/share.rs:10`](../../../../src/commands/share.rs#L10)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 1 relation of a part inside · [`src/commands/open.rs:68`](../../../../src/commands/open.rs#L68)
- [module `ikarita::cli`](cli.md) · approximate · 1 relation of a part inside · [`src/commands/map.rs:237`](../../../../src/commands/map.rs#L237)
- [module `ikarita::compare`](compare.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:13`](../../../../src/commands/check.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 11 relations of parts inside · [`src/commands.rs:24`](../../../../src/commands.rs#L24)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:25`](../../../../src/commands.rs#L25)
- [module `ikarita::history`](history.md) · approximate · 6 relations of parts inside · [`src/commands/now.rs:11`](../../../../src/commands/now.rs#L11)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 11 relations of parts inside · [`src/commands.rs:26`](../../../../src/commands.rs#L26)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 9 relations of parts inside · [`src/commands.rs:27`](../../../../src/commands.rs#L27)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code · [`src/commands.rs:108`](../../../../src/commands.rs#L108)
- [module `ikarita::position`](position.md) · approximate · 3 relations of parts inside · [`src/commands/now.rs:14`](../../../../src/commands/now.rs#L14)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/commands.rs:121`](../../../../src/commands.rs#L121)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 7 relations of parts inside · [`src/commands.rs:28`](../../../../src/commands.rs#L28)
- [module `ikarita::setup`](setup.md) · approximate · 12 relations of parts inside · [`src/commands/check.rs:19`](../../../../src/commands/check.rs#L19)
- [module `ikarita::sharing`](sharing.md) · approximate · 11 relations of parts inside · [`src/commands/share.rs:27`](../../../../src/commands/share.rs#L27)
- [module `ikarita::shown`](shown.md) · approximate · 5 relations of parts inside · [`src/commands/hooks.rs:20`](../../../../src/commands/hooks.rs#L20)
- [module `ikarita::skill`](skill.md) · approximate · 7 relations of parts inside · [`src/commands/first_map.rs:19`](../../../../src/commands/first_map.rs#L19)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 5 relations of parts inside · [`src/commands/now.rs:16`](../../../../src/commands/now.rs#L16)
- [module `ikarita::version`](version.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands.rs:30`](../../../../src/commands.rs#L30)
- [module `ikarita::write`](write.md) · approximate · 2 relations of parts inside · [`src/commands/map.rs:26`](../../../../src/commands/map.rs#L26)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita::cli`](cli.md) · approximate · `use` line, and 8 relations of parts inside · [`src/cli.rs:16`](../../../../src/cli.rs#L16)
- [module `ikarita::history`](history.md) · approximate · 1 relation of a part inside · [`src/history/old_map.rs:17`](../../../../src/history/old_map.rs#L17)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 5 relations of parts inside · [`src/hook.rs:14`](../../../../src/hook.rs#L14)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 3 relations of parts inside · [`src/setup.rs:27`](../../../../src/setup.rs#L27)

Indirect: 2 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This level has 9 parts inside, 22 related parts outside and 95 relations.

This level is too large for a picture on this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::check`](commands/check.md) · `<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing in the working folder. · uses 10, used by 1
- [module `ikarita::commands::hooks`](commands/hooks.md) · `<name> hooks` (11b, "The command hooks", D188 to D190): makes the git hooks that git uses in this repository run the tool. · uses 8, used by 1
- [module `ikarita::commands::map`](commands/map.md) · `<name> map` (10b): writes the committed map of the working folder in `docs/<name>/`, or with `--dry-run` only says what it would write. · uses 14, used by 1
- [module `ikarita::commands::open`](commands/open.md) · `<name> open` (10c): writes the interactive page of the working folder, with the changes that are not committed, as one file, and opens it in the browser (D61, D89). · uses 16, used by 1
- [module `ikarita::commands::share`](commands/share.md) · `<name> share` (14c, 10c): makes the snapshot of now with the code of `open`, locks it on this computer, sends the locked bytes to the share service, records the delete token, and prints the link with the key after `#`. · uses 13, used by 1
- [module `ikarita::commands::skill`](commands/skill.md) · `<name> skill` (15, 10c): installs the skill text that is inside the binary in each target, or prints it with `--print`. · uses 6, used by 1

### Row 2

- [module `ikarita::commands::unshare`](commands/unshare.md) · `<name> unshare <link or identifier>` (14c, "unshare"): deletes a share now with the delete token of the record. · uses 5, used by 1

### Row 3

- [module `ikarita::commands::first_map`](commands/first_map.md) · The parts of `map` that come with freshness (10b, steps 2, 8 and 9; 11b, 11c, 11d): the setup of the first map, the note `version-raised` with the change of the CI job file, and the repair of a conflict in the map folder. · uses 8, used by 2
- [module `ikarita::commands::now`](commands/now.md) · The snapshot of now, made by one code for `open` and `share` (14a, "The snapshot"; D84, D89): the map of now, the compared point and its map, the change, the ages, the check of the position after the map, and the values of the top level. · uses 7, used by 2
