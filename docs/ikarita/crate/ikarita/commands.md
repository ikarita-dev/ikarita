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

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line, and 13 relations of parts inside · [`src/commands.rs:25`](../../../../src/commands.rs#L25)
- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`src/commands.rs:26`](../../../../src/commands.rs#L26)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 6 relations of parts inside · [`src/commands/check_descriptions.rs:9`](../../../../src/commands/check_descriptions.rs#L9)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 18 relations of parts inside · [`src/commands.rs:27`](../../../../src/commands.rs#L27)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 3 relations of parts inside · [`src/commands/share.rs:10`](../../../../src/commands/share.rs#L10)
- [crate `ikarita-view`](../ikarita-view.md) · approximate · 3 relations of parts inside · [`src/commands/open.rs:130`](../../../../src/commands/open.rs#L130)
- [module `ikarita::agents`](agents.md) · approximate · 2 relations of parts inside · [`src/commands/map.rs:151`](../../../../src/commands/map.rs#L151)
- [module `ikarita::cli`](cli.md) · approximate · 2 relations of parts inside · [`src/commands/describe.rs:10`](../../../../src/commands/describe.rs#L10)
- [module `ikarita::code_tree`](code_tree.md) · approximate · `use` line, and 7 relations of parts inside · [`src/commands.rs:30`](../../../../src/commands.rs#L30)
- [module `ikarita::comment`](comment.md) · approximate · 2 relations of parts inside · [`src/commands/comment.rs:14`](../../../../src/commands/comment.rs#L14)
- [module `ikarita::compare`](compare.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:16`](../../../../src/commands/check.rs#L16)
- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, path in the code, and 8 relations of parts inside · [`src/commands.rs:31`](../../../../src/commands.rs#L31)
- [module `ikarita::descriptions`](descriptions.md) · approximate · 2 relations of parts inside · [`src/commands/check_descriptions.rs:13`](../../../../src/commands/check_descriptions.rs#L13)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 19 relations of parts inside · [`src/commands.rs:32`](../../../../src/commands.rs#L32)
- [module `ikarita::folder`](folder.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`src/commands.rs:33`](../../../../src/commands.rs#L33)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line, and 1 relation of a part inside · [`src/commands.rs:34`](../../../../src/commands.rs#L34)
- [module `ikarita::history`](history.md) · approximate · 16 relations of parts inside · [`src/commands/comment.rs:17`](../../../../src/commands/comment.rs#L17)
- [module `ikarita::ignored`](ignored.md) · approximate · `use` line, and 3 relations of parts inside · [`src/commands.rs:35`](../../../../src/commands.rs#L35)
- [module `ikarita::json_edits`](json_edits.md) · approximate · 1 relation of a part inside · [`src/commands/now.rs:17`](../../../../src/commands/now.rs#L17)
- [module `ikarita::leaving`](leaving.md) · approximate · 2 relations of parts inside · [`src/commands/now.rs:18`](../../../../src/commands/now.rs#L18)
- [module `ikarita::messages`](messages.md) · approximate · `use` line, and 20 relations of parts inside · [`src/commands.rs:36`](../../../../src/commands.rs#L36)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 13 relations of parts inside · [`src/commands.rs:37`](../../../../src/commands.rs#L37)
- [module `ikarita::parse_child`](parse_child.md) · approximate · path in the code, and 2 relations of parts inside · [`src/commands.rs:179`](../../../../src/commands.rs#L179)
- [module `ikarita::position`](position.md) · approximate · 4 relations of parts inside · [`src/commands/comment/link.rs:16`](../../../../src/commands/comment/link.rs#L16)
- [module `ikarita::readers`](readers.md) · approximate · path in the code · [`src/commands.rs:194`](../../../../src/commands.rs#L194)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 16 relations of parts inside · [`src/commands.rs:38`](../../../../src/commands.rs#L38)
- [module `ikarita::secret`](secret.md) · approximate · 1 relation of a part inside · [`src/commands/open/page_file.rs:18`](../../../../src/commands/open/page_file.rs#L18)
- [module `ikarita::serve`](serve.md) · approximate · 12 relations of parts inside · [`src/commands/open/background.rs:20`](../../../../src/commands/open/background.rs#L20)
- [module `ikarita::settings`](settings.md) · approximate · 2 relations of parts inside · [`src/commands/check.rs:24`](../../../../src/commands/check.rs#L24)
- [module `ikarita::setup`](setup.md) · approximate · 17 relations of parts inside · [`src/commands/check.rs:25`](../../../../src/commands/check.rs#L25)
- [module `ikarita::sharing`](sharing.md) · approximate · 19 relations of parts inside · [`src/commands/comment/link.rs:18`](../../../../src/commands/comment/link.rs#L18)
- [module `ikarita::shown`](shown.md) · approximate · 7 relations of parts inside · [`src/commands/describe.rs:21`](../../../../src/commands/describe.rs#L21)
- [module `ikarita::skill`](skill.md) · approximate · 7 relations of parts inside · [`src/commands/first_map.rs:22`](../../../../src/commands/first_map.rs#L22)
- [module `ikarita::snapshot`](snapshot.md) · approximate · 8 relations of parts inside · [`src/commands/comment.rs:21`](../../../../src/commands/comment.rs#L21)
- [module `ikarita::tree_json`](tree_json.md) · approximate · 1 relation of a part inside · [`src/commands/now.rs:23`](../../../../src/commands/now.rs#L23)
- [module `ikarita::unread_json`](unread_json.md) · approximate · 2 relations of parts inside · [`src/commands/open/differs.rs:15`](../../../../src/commands/open/differs.rs#L15)
- [module `ikarita::version`](version.md) · approximate · `use` line, and 4 relations of parts inside · [`src/commands.rs:40`](../../../../src/commands.rs#L40)
- [module `ikarita::write`](write.md) · approximate · 4 relations of parts inside · [`src/commands/map.rs:32`](../../../../src/commands/map.rs#L32)

Indirect: 14 more parts, through the parts above.

## Used by

- [binary `src/main.rs`](binary-ikarita.md) · approximate · 2 relations of parts inside · [`src/main.rs:25`](../../../../src/main.rs#L25)
- [module `ikarita::cli`](cli.md) · approximate · `use` line, and 12 relations of parts inside · [`src/cli.rs:19`](../../../../src/cli.rs#L19)
- [module `ikarita::description_file`](description_file.md) · approximate · 3 relations of parts inside · [`src/description_file/edit.rs:13`](../../../../src/description_file/edit.rs#L13)
- [module `ikarita::history`](history.md) · approximate · 2 relations of parts inside · [`src/history/addresses.rs:11`](../../../../src/history/addresses.rs#L11)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 6 relations of parts inside · [`src/hook.rs:15`](../../../../src/hook.rs#L15)
- [module `ikarita::setup`](setup.md) · approximate · `use` line, and 3 relations of parts inside · [`src/setup.rs:29`](../../../../src/setup.rs#L29)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 13 parts inside, 39 related parts outside and 170 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::commands::check`](commands/check.md) · `<name> check` (10b): compares the committed map with the map that the code gives, byte for byte, and writes nothing in the working folder. · uses 15, used by 1
- [module `ikarita::commands::comment`](commands/comment.md) · `<name> comment` (37a): prints the comment of a pull request, in Markdown. · uses 17, used by 1
- [module `ikarita::commands::describe`](commands/describe.md) · `<name> describe` (29b, D521): writes, removes, lists, imports and prunes the entries of the description files. · uses 10, used by 1
- [module `ikarita::commands::hooks`](commands/hooks.md) · `<name> hooks` (11b, "The command hooks", D188 to D190): makes the git hooks that git uses in this repository run the tool. · uses 8, used by 1
- [module `ikarita::commands::map`](commands/map.md) · `<name> map` (10b): writes the committed map of the working folder in `docs/<name>/`, or with `--dry-run` only says what it would write. · uses 22, used by 1
- [module `ikarita::commands::open`](commands/open.md) · `<name> open` (10c): writes the interactive page of the working folder, with the changes that are not committed, and opens it in the browser (D61, D89): from the local server, or as one file. · uses 22, used by 2

### Row 2

- [module `ikarita::commands::skill`](commands/skill.md) · `<name> skill` (15, 10c): installs the skill text that is inside the binary in each target, or prints it with `--print`. · uses 6, used by 1
- [module `ikarita::commands::unshare`](commands/unshare.md) · `<name> unshare <link or identifier>` (14c, "unshare"): deletes a share now with the delete token of the record. · uses 5, used by 1

### Row 3

- [module `ikarita::commands::check_descriptions`](commands/check_descriptions.md) · The rule of the descriptions in `check` (10b, D342, D343, D594): with a base commit, each part that the change since that commit touches and that has no description is a warning. · uses 8, used by 1
- [module `ikarita::commands::first_map`](commands/first_map.md) · The parts of `map` that come with freshness (10b, steps 2, 8 and 9; 11b, 11c, 11d): the setup of the first map, the note `version-raised` with the change of the CI job file, and the repair of a conflict in the map folder. · uses 9, used by 2
- [module `ikarita::commands::now`](commands/now.md) · The snapshot of now, made by one code for `open` and `share` (14a, "The snapshot"; D84, D89): the map of now, the compared point and its map, the change, the ages, the check of the position after the map, and the values of the top level. · uses 14, used by 3
- [module `ikarita::commands::share`](commands/share.md) · `<name> share` (14c, 10c): makes the snapshot of now with the code of `open`, locks it on this computer, sends the locked bytes to the share service, records the delete token, and prints the link with the key after `#`. · uses 13, used by 2
- [module `ikarita::commands::to_commit`](commands/to_commit.md) · Suggests the git commands that commit the files of ikarita after a map, and never takes a file of the person. · uses 10, used by 1
