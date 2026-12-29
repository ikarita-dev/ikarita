---
type: Part
title: "crate ikarita"
description: "The map of your code: a CLI tool that writes an always-current graphic view of the architecture of a Rust, Go, TypeScript, JavaScript, Ruby, PHP or Python repository."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita`

# crate `ikarita`

- Kind: crate
- Output: library, binary
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The map of your code: a CLI tool that writes an always-current graphic view of the architecture of a Rust, Go, TypeScript, JavaScript, Ruby, PHP or Python repository.

The doc comment:

> The tool as a library: the fixed list of readers, the messages, the
> commands, the skill, the change view (the history of git that `open`
> and `share` read), sharing and the writing of the committed map. The
> binary `src/main.rs` calls it, and the tests of the repository use it.

## Entry points and pages

None.

## Uses

- [content folder `skill`](../data-store/content-folder-skill.md) · approximate · reads `skill`, 1 relation of a part inside · [`src/skill.rs:19`](../../../src/skill.rs#L19)
- [crate `ikarita-core`](ikarita-core.md) · exact · Cargo dependency, and 56 relations of parts inside · [`Cargo.toml:87`](../../../Cargo.toml#L87)
- [crate `ikarita-exec`](ikarita-exec.md) · exact · Cargo dependency, path in the code, and 18 relations of parts inside · [`Cargo.toml:88`](../../../Cargo.toml#L88)
- [crate `ikarita-git`](ikarita-git.md) · exact · Cargo dependency, and 37 relations of parts inside · [`Cargo.toml:89`](../../../Cargo.toml#L89)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, and 115 relations of parts inside · [`Cargo.toml:79`](../../../Cargo.toml#L79)
- [crate `ikarita-reader-go`](ikarita-reader-go.md) · exact · Cargo dependency, and 1 relation of a part inside · [`Cargo.toml:81`](../../../Cargo.toml#L81)
- [crate `ikarita-reader-js`](ikarita-reader-js.md) · exact · Cargo dependency, and 1 relation of a part inside · [`Cargo.toml:83`](../../../Cargo.toml#L83)
- [crate `ikarita-reader-php`](ikarita-reader-php.md) · exact · Cargo dependency · [`Cargo.toml:85`](../../../Cargo.toml#L85)
- [crate `ikarita-reader-python`](ikarita-reader-python.md) · exact · Cargo dependency · [`Cargo.toml:86`](../../../Cargo.toml#L86)
- [crate `ikarita-reader-ruby`](ikarita-reader-ruby.md) · exact · Cargo dependency · [`Cargo.toml:84`](../../../Cargo.toml#L84)
- [crate `ikarita-reader-rust`](ikarita-reader-rust.md) · exact · Cargo dependency · [`Cargo.toml:80`](../../../Cargo.toml#L80)
- [crate `ikarita-reader-wrangler`](ikarita-reader-wrangler.md) · exact · Cargo dependency · [`Cargo.toml:82`](../../../Cargo.toml#L82)
- [crate `ikarita-share`](ikarita-share.md) · exact · Cargo dependency, and 11 relations of parts inside · [`Cargo.toml:92`](../../../Cargo.toml#L92)
- [crate `ikarita-view`](ikarita-view.md) · exact · Cargo dependency, and 4 relations of parts inside · [`Cargo.toml:90`](../../../Cargo.toml#L90)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 45 parts inside, 9 related parts outside and 285 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [binary `src/main.rs`](ikarita/binary-ikarita.md) · The binary: it gives the run of the tool the values of the process. · uses 5, used by 0

### Row 2

- [module `ikarita::cli`](ikarita/cli.md) · The run of the tool (10a): the arguments, the help and the version, the command, its exit code, and the error on both streams. · uses 11, used by 2

### Row 3

- [module `ikarita::commands`](ikarita/commands.md) · The commands `map` and `check` (10b), and what they share: the map of the working folder, the version rule of the README, and the shapes of their JSON results (10d). · uses 38, used by 6
- [module `ikarita::hook`](ikarita/hook.md) · `<name> hook <event>` (10c, 11a): only for the hook scripts of the tool and the lines that a repository with its own folder of hooks adds (D121). · uses 19, used by 1

### Row 4

- [module `ikarita::agents`](ikarita/agents.md) · The block of the tool in `AGENTS.md` (D340): the rules for any agent, between two marker lines, which `map` and the hook keep current. · uses 6, used by 2
- [module `ikarita::descriptions`](ikarita/descriptions.md) · The rule of the descriptions (10b, 11a, D341 to D343, D594): the parts that a change touches and that have no description. · uses 9, used by 2
- [module `ikarita::messages`](ikarita/messages.md) · The messages of the commands `map` and `check` (10d): the common errors, the messages of map and check, and the usage errors. · uses 9, used by 19
- [module `ikarita::settings`](ikarita/settings.md) · The settings file `<name>.toml` at the root of git (D346, D594): its one table `[descriptions]` holds `required`. · uses 4, used by 1

### Row 5

- [module `ikarita::description_file`](ikarita/description_file.md) · The description files of `docs/<name>/descriptions/` (29a, D513): descriptions of parts outside the code files, with who wrote each text, when, and for which code. · uses 18, used by 6
- [module `ikarita::serve`](ikarita/serve.md) · The local server of `open` (23b, 23c; D347 to D350, D1021): only the standard library, `127.0.0.1` only, one thread for each connection, the page as one complete file. · uses 16, used by 2

### Row 6

- [module `ikarita::code_tree`](ikarita/code_tree.md) · Gives the files of the working folder or of a commit to the map, and the content of a picture only when something asks for it. · uses 7, used by 4
- [module `ikarita::replies`](ikarita/replies.md) · The kept replies of the parse children (03e, "The kept replies"; D1104): a run parses only the files that changed since an earlier run. · uses 5, used by 3

### Row 7

- [module `ikarita::history`](ikarita/history.md) · The change view as a library (13a, 13b): what `open` and `share` read from the git history. · uses 17, used by 7
- [module `ikarita::secret`](ikarita/secret.md) · The secret of the user (13a, "The kept files"; D1103): 32 random bytes in the cache folder of the user, outside of each repository. · uses 4, used by 2

### Row 8

- [module `ikarita::setup`](ikarita/setup.md) · The setup of freshness (11b, 11c): the hook scripts and their installation, the merge setting, the check of the hooks (D121), and the CI job file. · uses 15, used by 6
- [module `ikarita::skill`](ikarita/skill.md) · The skill (15): the text that tells an agent how to use the tool. · uses 7, used by 4

### Row 9

- [module `ikarita::sharing`](ikarita/sharing.md) · What `share` and `unshare` need besides the snapshot and the lock (14a, 14c): the address of the service and the argument of `unshare`, the requests to the service, the local record of the shares, and the delete token. · uses 7, used by 4
- [module `ikarita::write`](ikarita/write.md) · The writing of the map folder (09a, the steps 3, 4 and 6 of the safety rule; 10a, "No partial map"): the new bytes of each map file go to a temporary file in the same folder first; when each of them is written, the tool renames them, deletes the old files, and removes the empty folders. · uses 8, used by 7

### Row 10

- [module `ikarita::comment_reader`](ikarita/comment_reader.md) · The comments of the files of a tree for the hash of the code (29a, D595): asks the reader of each language, in its parse child when the tool has one (03e), as for the parse of the map. · uses 6, used by 3
- [module `ikarita::compare`](ikarita/compare.md) · The map files against the folder (09a, "The safety rule"; 10b): the action of each file for `map`, with the checks 1 and 2 of the safety rule, and the group of each file for `check`. · uses 4, used by 3
- [module `ikarita::defects`](ikarita/defects.md) · Turns each defect of the tool into the error internal with its place, so that a stop never comes without a message. · uses 2, used by 3
- [module `ikarita::folder`](ikarita/folder.md) · The files of the map folder `docs/<name>/` (09a, which files are files of the tool): each file of the tree in the folder is a file of the tool, a foreign file, or a temporary file that a run left. · uses 5, used by 8
- [module `ikarita::ignored`](ikarita/ignored.md) · Map files that git ignores: the `.gitignore` of the map folder lets git take each page (09a), except when a person ignores the whole folder or has a file of their own there; then a message names the rule. · uses 7, used by 2
- [module `ikarita::merge_driver`](ikarita/merge_driver.md) · `<name> merge-driver <base> <current> <other> <path>` (11d): the merge driver of the map folder, which git runs for each file of `docs/<name>/` that both branches changed. · uses 4, used by 1
- [module `ikarita::output`](ikarita/output.md) · Standard output and standard error (10a): the result on standard output, each error, warning and note on standard error with the prefix `<name>: `, colour only where it is allowed, and the items of `warnings` of the JSON result. · uses 4, used by 9
- [module `ikarita::position`](ikarita/position.md) · The position text that `open` and `share` take (10a, "The position text"; 12f, "The text"): the strict check of its steps 1 to 4, and its canonical text, which becomes `start` of the snapshot (14a). · uses 2, used by 2
- [module `ikarita::repository`](ikarita/repository.md) · The repository of a command (10a, "The repository"; 03a): git and its version, the root of the working folder, and the list of its files. · uses 4, used by 9
- [module `ikarita::snapshot`](ikarita/snapshot.md) · The snapshot (14a, "The snapshot"): the one JSON document that the interactive page draws. · uses 10, used by 3

### Row 11

- [module `ikarita::change_json`](ikarita/change_json.md) · The JSON form of the change data (07c, "The data of the change"): the names of the JSON keys of 07c, in the form of the map data (02c). · uses 3, used by 1
- [module `ikarita::comment`](ikarita/comment.md) · The comment of a pull request (37a): what a change touches, in Markdown, for a person who never installed the tool. · uses 3, used by 2
- [module `ikarita::errors`](ikarita/errors.md) · The messages of the errors that stop the core (10d, "The errors of the readers" and `internal`; 10a, "Standard output and standard error"): the code, the line `<reason>. <repair>`, and the detail lines. · uses 3, used by 16
- [module `ikarita::guarded`](ikarita/guarded.md) · The reads of the files of the tool and of its settings in a repository that somebody else made (03a, D1080): no symbolic link at the path or on the way to it, no wait on a FIFO or a device, and a limit of size. · uses 2, used by 10
- [module `ikarita::parse_child`](ikarita/parse_child.md) · The parse child of the tool (03e, "The parse child"; D156, D163): the binary turns it on with the path of its own executable, and the runner of `go` then starts the tool again as a child for the parse of the files of a language. · uses 4, used by 4
- [module `ikarita::tree_json`](ikarita/tree_json.md) · Gives the list "Parts" the paths and changes of git, and writes its rows into the snapshot of the page. · uses 3, used by 2

### Row 12

- [module `ikarita::folders_json`](ikarita/folders_json.md) · Puts the folders of the map into the page, with the boxes inside each folder and the number of relations between them. · uses 2, used by 1
- [module `ikarita::json_edits`](ikarita/json_edits.md) · Finds the edits that make one JSON value from another one. · uses 0, used by 1
- [module `ikarita::leaving`](ikarita/leaving.md) · Decides which new files a page or a share that leaves the computer must not name: each file in no commit, except the one that a part of code comes from and the file by which a reader finds an App. · uses 4, used by 2
- [module `ikarita::place`](ikarita/place.md) · A file below a trusted folder, reached through the handle of each folder on its way (09a, 13a): no symbolic link is followed, so nothing is read, written or deleted outside of the trusted folder, also when a folder is replaced by a link during the run. · uses 0, used by 7
- [module `ikarita::places_json`](ikarita/places_json.md) · The JSON form of the places (08a, "The output"; 08b, "The text form"): the names of the keys of 08a, in the form of the map data (02c), and each number in the text form of 08b. · uses 2, used by 1
- [module `ikarita::reach_json`](ikarita/reach_json.md) · Writes, in the data of the page, the routes that reach each file. · uses 2, used by 1
- [module `ikarita::readers`](ikarita/readers.md) · The fixed list of readers (16a, 03a, D75): the core gets it as an argument, so it does not depend on a reader. · uses 1, used by 3
- [module `ikarita::shown`](ikarita/shown.md) · The rule of the characters that cannot be printed (10a, "Standard output and standard error"): in a line of text, each control character and each other character that cannot be printed is its escape, so that a file name cannot add a line, move the cursor or change a colour. · uses 0, used by 7
- [module `ikarita::snapshot_map`](ikarita/snapshot_map.md) · The map data in a snapshot (14a, "The map data in the snapshot"; D162): the map data of 02c, in its key order, without the keys that the page never reads: `kind`, `span` and `files` of a part, `place` and `lastLine` of a text of a description, and `pattern` of an entry point and of a page. · uses 1, used by 3
- [module `ikarita::unread_json`](ikarita/unread_json.md) · Gives the page the files that a map could not read, with their line, so the person knows what is missing and why. · uses 1, used by 3
- [module `ikarita::version`](ikarita/version.md) · The versions of a map (11c, "The versions"): `x-<name>-version` of the README, compared with the version of the tool by the rules of SemVer 2.0 (D157). · uses 1, used by 6
