---
type: Part
title: "module ikarita::messages"
description: "The messages of the commands `map` and `check` (10d): the common errors, the messages of map and check, and the usage errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::messages`

# module `ikarita::messages`

- Kind: module
- Code: [`src/messages.rs`](../../../../src/messages.rs)

## What it does

> The messages of the commands `map` and `check` (10d): the common
> errors, the messages of map and check, and the usage errors. Each text
> is the one of the table of 10d, with the name of the tool from its one
> definition.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · path in the code, and 1 relation of a part inside · [`src/messages.rs:154`](../../../../src/messages.rs#L154)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/messages.rs:8`](../../../../src/messages.rs#L8)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 14 relations of parts inside · [`src/messages.rs:9`](../../../../src/messages.rs#L9)
- [crate `ikarita-share`](../ikarita-share.md) · approximate · 1 relation of a part inside · [`src/messages/share.rs:5`](../../../../src/messages/share.rs#L5)
- [module `ikarita::errors`](errors.md) · approximate · `use` line, path in the code, and 11 relations of parts inside · [`src/messages.rs:11`](../../../../src/messages.rs#L11)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/messages/settings.rs:8`](../../../../src/messages/settings.rs#L8)
- [module `ikarita::setup`](setup.md) · approximate · 1 relation of a part inside · [`src/messages/hook_line.rs:10`](../../../../src/messages/hook_line.rs#L10)
- [module `ikarita::shown`](shown.md) · approximate · 1 relation of a part inside · [`src/messages/describe_words.rs:5`](../../../../src/messages/describe_words.rs#L5)
- [module `ikarita::version`](version.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/messages.rs:13`](../../../../src/messages.rs#L13)

Indirect: 43 more parts, through the parts above.

## Used by

- [module `ikarita::agents`](agents.md) · approximate · `use` line · [`src/agents.rs:23`](../../../../src/agents.rs#L23)
- [module `ikarita::cli`](cli.md) · approximate · 3 relations of parts inside · [`src/cli/args.rs:9`](../../../../src/cli/args.rs#L9)
- [module `ikarita::code_tree`](code_tree.md) · approximate · `use` line · [`src/code_tree.rs:16`](../../../../src/code_tree.rs#L16)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 20 relations of parts inside · [`src/commands.rs:36`](../../../../src/commands.rs#L36)
- [module `ikarita::compare`](compare.md) · approximate · `use` line, path in the code · [`src/compare.rs:13`](../../../../src/compare.rs#L13)
- [module `ikarita::description_file`](description_file.md) · approximate · `use` line, and 3 relations of parts inside · [`src/description_file.rs:26`](../../../../src/description_file.rs#L26)
- [module `ikarita::descriptions`](descriptions.md) · approximate · `use` line · [`src/descriptions.rs:23`](../../../../src/descriptions.rs#L23)
- [module `ikarita::history`](history.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`src/history.rs:39`](../../../../src/history.rs#L39)
- [module `ikarita::hook`](hook.md) · approximate · `use` line, and 5 relations of parts inside · [`src/hook.rs:18`](../../../../src/hook.rs#L18)
- [module `ikarita::ignored`](ignored.md) · approximate · `use` line · [`src/ignored.rs:7`](../../../../src/ignored.rs#L7)
- [module `ikarita::output`](output.md) · approximate · `use` line · [`src/output.rs:13`](../../../../src/output.rs#L13)
- [module `ikarita::position`](position.md) · approximate · `use` line · [`src/position.rs:6`](../../../../src/position.rs#L6)
- [module `ikarita::repository`](repository.md) · approximate · `use` line · [`src/repository.rs:13`](../../../../src/repository.rs#L13)
- [module `ikarita::serve`](serve.md) · approximate · 1 relation of a part inside · [`src/serve/describe.rs:20`](../../../../src/serve/describe.rs#L20)
- [module `ikarita::settings`](settings.md) · approximate · `use` line · [`src/settings.rs:16`](../../../../src/settings.rs#L16)
- [module `ikarita::setup`](setup.md) · approximate · 7 relations of parts inside · [`src/setup/driver.rs:22`](../../../../src/setup/driver.rs#L22)
- [module `ikarita::sharing`](sharing.md) · approximate · 3 relations of parts inside · [`src/sharing/answer.rs:11`](../../../../src/sharing/answer.rs#L11)
- [module `ikarita::skill`](skill.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`src/skill.rs:16`](../../../../src/skill.rs#L16)
- [module `ikarita::write`](write.md) · approximate · `use` line · [`src/write.rs:19`](../../../../src/write.rs#L19)

Indirect: 10 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 14 parts inside, 9 related parts outside and 32 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::messages::describe_words`](messages/describe_words.md) · The lines that `describe` prints on standard output (29b). · uses 2, used by 1
- [module `ikarita::messages::description_file`](messages/description_file.md) · The messages of the description files and of the command `describe` (29a, 29b, 10d). · uses 2, used by 0
- [module `ikarita::messages::descriptions`](messages/descriptions.md) · The messages of the rule of the descriptions (10d, D341 to D343) and of the block of `AGENTS.md` (D340). · uses 2, used by 0
- [module `ikarita::messages::freshness`](messages/freshness.md) · The messages of freshness (10d, "The messages of map and check" for the setup, "The messages of the hook"; 11a, 11b, 11c), with the name of the tool from its one definition. · uses 2, used by 0
- [module `ikarita::messages::history`](messages/history.md) · The messages of the change view (10d; 13a): `since-not-commit`, `look-not-recorded` and `compared-map-failed`. · uses 2, used by 0
- [module `ikarita::messages::hook_line`](messages/hook_line.md) · The text that a hook of the repository needs (11b, "The check of the hooks"): the line for a hook file and for lefthook and husky, the item of `repos:` for the pre-commit framework, the warning `hook-line-needed` of `hooks` that gives them, and the one short line `hooks-missing` of `map` and `check` (D188). · uses 2, used by 0

### Row 2

- [module `ikarita::messages::ignored`](messages/ignored.md) · Says which files git ignores and what that takes off the map: a map file that cannot be committed, or code with routes or tables. · uses 3, used by 0
- [module `ikarita::messages::open`](messages/open.md) · The messages of `open` (10d, "The messages of open"): `bad-position`, `no-cache-folder`, `out-is-folder` and `out-in-map-folder`. · uses 3, used by 0
- [module `ikarita::messages::programs`](messages/programs.md) · The words for a program of the computer that the tool needs and does not find (10d): `git` and `go`. · uses 2, used by 0
- [module `ikarita::messages::settings`](messages/settings.md) · The messages of the settings file `<name>.toml` (D346, D590, D594) and of the local server. · uses 3, used by 0
- [module `ikarita::messages::share`](messages/share.md) · The messages of `share` and `unshare` (10d, "The messages of share and unshare"; 14c owns when each one happens). · uses 3, used by 0
- [module `ikarita::messages::skill`](messages/skill.md) · The messages of `skill` (10d, "The messages of skill"), and the note `skill-outdated` of `map` and `open`. · uses 2, used by 0

### Row 3

- [module `ikarita::messages::unread`](messages/unread.md) · Tells the person in the terminal which file to repair, what is missing on the map because of it, and that it comes back. · uses 1, used by 0
- [module `ikarita::messages::usage`](messages/usage.md) · The usage errors of the arguments (10a, "Options and usage errors"; 10d, "The common errors"): code `usage`, exit 2. · uses 2, used by 0
