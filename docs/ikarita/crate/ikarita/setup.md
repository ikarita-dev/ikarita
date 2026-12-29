---
type: Part
title: "module ikarita::setup"
description: "The setup of freshness (11b, 11c): the hook scripts and their installation, the merge setting, the check of the hooks (D121), and the CI job file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::setup`

# module `ikarita::setup`

- Kind: module
- Code: [`src/setup.rs`](../../../../src/setup.rs)

## What it does

> The setup of freshness (11b, 11c): the hook scripts and their
> installation, the merge setting, the check of the hooks (D121), and the
> CI job file. `map`, `check`, `open` and `share` repair the setup and
> check the hooks before their own work; the first `map` does the whole
> setup after it wrote the map. `hooks` writes the hooks into a shared
> folder of hooks when a person runs it (see `shared`, D188 to D190).

## Entry points and pages

None.

## Uses

- [crate `ikarita-exec`](../ikarita-exec.md) · approximate · 1 relation of a part inside · [`src/setup/manager.rs:9`](../../../../src/setup/manager.rs#L9)
- [crate `ikarita-git`](../ikarita-git.md) · approximate · 1 relation of a part inside · [`src/setup/shared.rs:14`](../../../../src/setup/shared.rs#L14)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · 11 relations of parts inside · [`src/setup/ci_job.rs:11`](../../../../src/setup/ci_job.rs#L11)
- [crate `ikarita-reader-go`](../ikarita-reader-go.md) · approximate · 1 relation of a part inside · [`src/setup/ci_job.rs:12`](../../../../src/setup/ci_job.rs#L12)
- [module `ikarita::commands`](commands.md) · approximate · `use` line, and 3 relations of parts inside · [`src/setup.rs:29`](../../../../src/setup.rs#L29)
- [module `ikarita::comment`](comment.md) · approximate · 1 relation of a part inside · [`src/setup/comment_job.rs:13`](../../../../src/setup/comment_job.rs#L13)
- [module `ikarita::folder`](folder.md) · approximate · `use` line · [`src/setup.rs:30`](../../../../src/setup.rs#L30)
- [module `ikarita::guarded`](guarded.md) · approximate · `use` line, and 2 relations of parts inside · [`src/setup.rs:31`](../../../../src/setup.rs#L31)
- [module `ikarita::messages`](messages.md) · approximate · 7 relations of parts inside · [`src/setup/driver.rs:22`](../../../../src/setup/driver.rs#L22)
- [module `ikarita::output`](output.md) · approximate · `use` line, and 4 relations of parts inside · [`src/setup.rs:32`](../../../../src/setup.rs#L32)
- [module `ikarita::place`](place.md) · approximate · 1 relation of a part inside · [`src/setup/safe_write.rs:13`](../../../../src/setup/safe_write.rs#L13)
- [module `ikarita::repository`](repository.md) · approximate · `use` line, and 4 relations of parts inside · [`src/setup.rs:33`](../../../../src/setup.rs#L33)
- [module `ikarita::sharing`](sharing.md) · approximate · 1 relation of a part inside · [`src/setup/comment_job.rs:15`](../../../../src/setup/comment_job.rs#L15)
- [module `ikarita::skill`](skill.md) · approximate · `use` line · [`src/setup.rs:34`](../../../../src/setup.rs#L34)
- [module `ikarita::write`](write.md) · approximate · 1 relation of a part inside · [`src/setup/safe_write.rs:14`](../../../../src/setup/safe_write.rs#L14)

Indirect: 37 more parts, through the parts above.

## Used by

- [module `ikarita::agents`](agents.md) · approximate · `use` line, and 1 relation of a part inside · [`src/agents.rs:26`](../../../../src/agents.rs#L26)
- [module `ikarita::commands`](commands.md) · approximate · 17 relations of parts inside · [`src/commands/check.rs:25`](../../../../src/commands/check.rs#L25)
- [module `ikarita::description_file`](description_file.md) · approximate · 1 relation of a part inside · [`src/description_file.rs:28`](../../../../src/description_file.rs#L28)
- [module `ikarita::hook`](hook.md) · approximate · 4 relations of parts inside · [`src/hook/events.rs:28`](../../../../src/hook/events.rs#L28)
- [module `ikarita::messages`](messages.md) · approximate · 1 relation of a part inside · [`src/messages/hook_line.rs:10`](../../../../src/messages/hook_line.rs#L10)
- [module `ikarita::skill`](skill.md) · approximate · 1 relation of a part inside · [`src/skill/at_map.rs:17`](../../../../src/skill/at_map.rs#L17)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 13 parts inside, 16 related parts outside and 72 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita::setup::install`](setup/install.md) · Installing the hooks and the merge setting (11b, "Installing the hooks"). · uses 12, used by 3

### Row 2

- [module `ikarita::setup::probe`](setup/probe.md) · The check of the hooks (11b, D121): for each event, the hook file of the repository must be a regular file that the user can run, and it, or a configuration file of its hook manager, must call the tool (see `manager::calls`). · uses 6, used by 1

### Row 3

- [module `ikarita::setup::plan`](setup/plan.md) · What the installation does with the file of each event (11b, "Installing the hooks", step 3), decided from the files as they are under the lock of the installation; and the path of the binary that the scripts name. · uses 4, used by 2
- [module `ikarita::setup::shared`](setup/shared.md) · The folder of the hooks that git uses, for the command `hooks` (11b, "The command hooks", D188 to D190). · uses 8, used by 2

### Row 4

- [module `ikarita::setup::ci_job`](setup/ci_job.md) · The CI job file (11c, "The CI job file"): its exact text for a repository with and without a Go module, the choice of the `go.mod`, its writing at the first map, and the change of its line `<NAME>_VERSION` when the map gets a newer version. · uses 5, used by 3
- [module `ikarita::setup::driver`](setup/driver.md) · The merge setting of the clone (11b, "Installing the hooks", step 4; 11d): the two local keys `merge.<name>.name` and `merge.<name>.driver`. · uses 6, used by 1
- [module `ikarita::setup::kept`](setup/kept.md) · The kept hook of the repository (11b): a hook that the tool did not write moves to `<hooks>/before-<name>/<event>`, a folder of its own, so that its file name is still the name of its event (a hook that dispatches on `basename "$0"` still works). · uses 3, used by 2
- [module `ikarita::setup::manager`](setup/manager.md) · The hook managers that the tool knows (11b, "The hook managers"): how the script of a manager is recognised, the configuration files that the check of the hooks reads, the bounded read of a hook or of such a file, and the line that calls the tool. · uses 5, used by 3

### Row 5

- [module `ikarita::setup::comment_job`](setup/comment_job.md) · The CI job file of the comment (37a, 37b): `comment --on` writes it. · uses 6, used by 2
- [module `ikarita::setup::lock`](setup/lock.md) · The lock of the installation of the hooks (11b, "Installing the hooks"): one installation at a time in a clone, so that two commands at the same time never move the hook of the repository twice. · uses 1, used by 1
- [module `ikarita::setup::safe_write`](setup/safe_write.md) · The writing of a file of the setup (11b, 11c): the new bytes go to a temporary file in the same folder, get their mode, and are renamed onto the file. · uses 3, used by 6
- [module `ikarita::setup::script`](setup/script.md) · The hook script (11b, "The hook scripts"): one text for each event, with the absolute path of the binary that wrote it. · uses 4, used by 5
- [module `ikarita::setup::search_path`](setup/search_path.md) · The search of a program by the texts that git runs with `sh` (11b, D1082): the hook scripts, the line of a hook manager and the merge driver. · uses 0, used by 4
