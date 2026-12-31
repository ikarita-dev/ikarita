---
type: Part
title: "crate ikarita-model"
description: "The map data, its JSON form, the stable names and the types of the reader boundary."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-model`

# crate `ikarita-model`

- Kind: crate
- Output: library
- Code: [`crates/model/src/lib.rs`](../../../crates/model/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The map data, its JSON form, the stable names and the types of the reader boundary.

The doc comment:

> The map data, its JSON form, the stable names and the types of the
> reader boundary.

## Entry points and pages

None.

## Uses

- [content folder `crates/model/catalog`](../data-store/content-folder-crates~2fmodel~2fcatalog.md) · approximate · reads `crates/model/catalog`, 1 relation of a part inside · [`crates/model/src/catalog.rs:14`](../../../crates/model/src/catalog.rs#L14)

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, and 116 relations of parts inside · [`Cargo.toml:79`](../../../Cargo.toml#L79)
- [crate `ikarita-core`](ikarita-core.md) · exact · Cargo dependency, `use` line, and 155 relations of parts inside · [`crates/core/Cargo.toml:11`](../../../crates/core/Cargo.toml#L11)
- [crate `ikarita-exec`](ikarita-exec.md) · exact · Cargo dependency, and 7 relations of parts inside · [`crates/exec/Cargo.toml:11`](../../../crates/exec/Cargo.toml#L11)
- [crate `ikarita-reader-go`](ikarita-reader-go.md) · exact · Cargo dependency, `use` line, path in the code, and 36 relations of parts inside · [`crates/reader-go/Cargo.toml:11`](../../../crates/reader-go/Cargo.toml#L11)
- [crate `ikarita-reader-js`](ikarita-reader-js.md) · exact · Cargo dependency, `use` line, path in the code, and 39 relations of parts inside · [`crates/reader-js/Cargo.toml:12`](../../../crates/reader-js/Cargo.toml#L12)
- [crate `ikarita-reader-php`](ikarita-reader-php.md) · exact · Cargo dependency, `use` line, path in the code, and 58 relations of parts inside · [`crates/reader-php/Cargo.toml:12`](../../../crates/reader-php/Cargo.toml#L12)
- [crate `ikarita-reader-python`](ikarita-reader-python.md) · exact · Cargo dependency, `use` line, path in the code, and 69 relations of parts inside · [`crates/reader-python/Cargo.toml:11`](../../../crates/reader-python/Cargo.toml#L11)
- [crate `ikarita-reader-ruby`](ikarita-reader-ruby.md) · exact · Cargo dependency, `use` line, path in the code, and 49 relations of parts inside · [`crates/reader-ruby/Cargo.toml:12`](../../../crates/reader-ruby/Cargo.toml#L12)
- [crate `ikarita-reader-rust`](ikarita-reader-rust.md) · exact · Cargo dependency, `use` line, path in the code, and 60 relations of parts inside · [`crates/reader-rust/Cargo.toml:11`](../../../crates/reader-rust/Cargo.toml#L11)
- [crate `ikarita-reader-wrangler`](ikarita-reader-wrangler.md) · exact · Cargo dependency, `use` line, path in the code, and 9 relations of parts inside · [`crates/reader-wrangler/Cargo.toml:12`](../../../crates/reader-wrangler/Cargo.toml#L12)
- [crate `ikarita-share`](ikarita-share.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/share/Cargo.toml:11`](../../../crates/share/Cargo.toml#L11)
- [crate `ikarita-view`](ikarita-view.md) · exact · Cargo dependency, `use` line · [`crates/view/Cargo.toml:13`](../../../crates/view/Cargo.toml#L13)
- [crate `xtask`](xtask.md) · exact · Cargo dependency, and 7 relations of parts inside · [`xtask/Cargo.toml:13`](../../../xtask/Cargo.toml#L13)

Indirect: 3 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 32 parts inside, 9 related parts outside and 89 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::boundary`](ikarita-model/boundary.md) · The reader boundary (03a): what a reader receives (`Tree`), what it gives back (`Facts`), and the trait `Reader`. · uses 13, used by 0
- [module `ikarita-model::catalog`](ikarita-model/catalog.md) · The catalog of known packages (21b, D273 to D275): the one table that maps a package of npm, crates.io or Go modules, or the host of an address (22b, D303), to an outside service or a database engine. · uses 2, used by 8
- [module `ikarita-model::code_files`](ikarita-model/code_files.md) · Parses the code files of a reader in its parse child: the limits of a file, the reply for each file, and what a language must give. · uses 4, used by 0
- [module `ikarita-model::data_file`](ikarita-model/data_file.md) · The text files that a reader reads as data (a manifest, a template, a schema), with one limit of size, so that a huge file never fills the memory (03a). · uses 0, used by 0
- [module `ikarita-model::json`](ikarita-model/json.md) · The JSON form of the map data, byte by byte (02c): the writer and the reader. · uses 2, used by 0
- [module `ikarita-model::name`](ikarita-model/name.md) · The one definition of the name of the product (D30, D62, D148). · uses 0, used by 0
- [module `ikarita-model::once`](ikarita-model/once.md) · Results that a reader looks for one time each, also when they need each other in a circle. · uses 0, used by 0

### Row 2

- [module `ikarita-model::page_files`](ikarita-model/page_files.md) · The files that a page asks from its own site (33d, "The templates and the scripts"): the scripts and the styles of a static folder. · uses 3, used by 2
- [module `ikarita-model::pattern`](ikarita-model/pattern.md) · The part of the boundary of a pattern (03c) that does not depend on the syntax tree of a reader: what a pattern gives, one item that it finds, and the budget that keeps its work linear on hostile input. · uses 2, used by 0
- [module `ikarita-model::route`](ikarita-model/route.md) · The match of a path with a route (22c, "The match of a path"): segment by segment, with the dynamic and the catch-all segments of the frameworks, and an open path whose end is not known. · uses 0, used by 0
- [module `ikarita-model::sql`](ikarita-model/sql.md) · The tables of an SQL text (33d, "The tables"): the names that a statement reads and writes, and the tables that `CREATE TABLE` makes. · uses 1, used by 4
- [module `ikarita-model::stack`](ikarita-model/stack.md) · The thread with a large stack on which a reader parses and walks its files (04b, 05a). · uses 1, used by 0
- [module `ikarita-model::unread`](ikarita-model/unread.md) · Says which file could not be read, at which line and why. · uses 0, used by 0

### Row 3

- [module `ikarita-model::folder_call`](ikarita-model/folder_call.md) · The folders that compiled code reads or serves (28a, "The second release"): from the calls of a Go or a Rust file to the paths that it reads, the folders that it serves, and the entries of a path that the map cannot know. · uses 4, used by 1
- [module `ikarita-model::parse_units`](ikarita-model/parse_units.md) · The replies of many units of a reader (03e; D1100): through its channel, or with none from its server in this process, with the same code. · uses 2, used by 1
- [module `ikarita-model::table_use`](ikarita-model/table_use.md) · The use of a table by the code (33d, "The data"): which function reads or writes which table, for the data of a request. · uses 2, used by 1

### Row 4

- [module `ikarita-model::address`](ikarita-model/address.md) · The addresses of the code (22a, D301, D302): what an address is, its host, the hosts that are never a service, and the facts of the readers that the core joins (the address join, the path join). · uses 2, used by 1
- [module `ikarita-model::check`](ikarita-model/check.md) · The rules of the map data that a program can check on the data alone (02a, 02b, 02c): the order of each list, the fields that are never null or empty, the tree of parts, the relations and the form of each path and line. · uses 5, used by 1
- [module `ikarita-model::folder_part`](ikarita-model/folder_part.md) · The folders that the running app needs and that are not code (28a): a content folder that the code reads and a static folder that a website serves, with the read of a path that gives them. · uses 4, used by 3
- [module `ikarita-model::map`](ikarita-model/map.md) · The map data (02a, 02b, 02c): the one document that holds the model. · uses 4, used by 12
- [module `ikarita-model::package`](ikarita-model/package.md) · The facts of the readers that the core joins after the parts (21a, 21c): a package of the catalog that a part declares or uses, an environment variable that a part reads, and the code that a job runs. · uses 3, used by 1
- [module `ikarita-model::request_path`](ikarita-model/request_path.md) · The facts of the path of a request: a stop is a file or one method of it, a step goes from one stop to the next, and a start is a route. · uses 2, used by 2
- [module `ikarita-model::runner`](ikarita-model/runner.md) · The outside commands of a reader and the errors of a reader (03a): the `CommandRunner`, its output and its errors, and `ReaderError`. · uses 4, used by 4

### Row 5

- [module `ikarita-model::kind`](ikarita-model/kind.md) · The kind of a part (02a, D32, D204): an open list. · uses 1, used by 4
- [module `ikarita-model::stable_name`](ikarita-model/stable_name.md) · The stable names of the parts (02d, D34): the grammar, the crate key, the folders. · uses 3, used by 9

### Row 6

- [module `ikarita-model::comments`](ikarita-model/comments.md) · The comments of a code file (29a, "The hash of the code"; D595): a reader finds them with its parse, and the core leaves them out of the hash of the code, so that a comment that comes, changes or goes is no change of the code. · uses 0, used by 1
- [module `ikarita-model::description`](ikarita-model/description.md) · The description of a part (02b, 29a): its summary, the text of its entry in a description file, and the texts of the code. · uses 1, used by 3
- [module `ikarita-model::parse`](ikarita-model/parse.md) · The parse child (03e, "The parse child"; D156, D163): a reader sends the work of its parse as requests, and gets the replies. · uses 0, used by 4
- [module `ikarita-model::path`](ikarita-model/path.md) · The form of a path in the model (02a, 02d, 03a): relative to the root of the repository, with `/` between the names, and never `.` or `..` as a name. · uses 0, used by 2
- [module `ikarita-model::repo_path`](ikarita-model/repo_path.md) · The paths of a repository for a reader: the folder and the name of a path, a path from a folder, and the folders that each reader skips. · uses 0, used by 9
- [module `ikarita-model::tokens`](ikarita-model/tokens.md) · Counts the tokens of a code file before its parse, so that the readers of JavaScript, Ruby and PHP refuse a file that would take too much time or memory. · uses 0, used by 5
- [module `ikarita-model::values`](ikarita-model/values.md) · The closed lists of machine values of the model: roles, outputs, interface types, the names of the facts of a data store, the facts of the relation "uses" (02a, 02b), and the values of the reader boundary (03a). · uses 0, used by 10
