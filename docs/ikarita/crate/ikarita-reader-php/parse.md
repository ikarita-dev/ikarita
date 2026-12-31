---
type: Part
title: "module ikarita-reader-php::parse"
description: "Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::parse`

# module `ikarita-reader-php::parse`

- Kind: module
- Code: [`crates/reader-php/src/parse.rs`](../../../../crates/reader-php/src/parse.rs)

## What it does

> Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f30c41b. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/parse/address.rs:4`](../../../../crates/reader-php/src/parse/address.rs#L4)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/parse/eval/chain.rs:6`](../../../../crates/reader-php/src/parse/eval/chain.rs#L6)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::cake`](cake.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/cake.rs:2`](../../../../crates/reader-php/src/cake.rs#L2)
- [module `ikarita-reader-php::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/child.rs:3`](../../../../crates/reader-php/src/child.rs#L3)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · `use` line · [`crates/reader-php/src/classes.rs:6`](../../../../crates/reader-php/src/classes.rs#L6)
- [module `ikarita-reader-php::commands`](commands.md) · approximate · `use` line · [`crates/reader-php/src/commands.rs:4`](../../../../crates/reader-php/src/commands.rs#L4)
- [module `ikarita-reader-php::comments`](comments.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/comments.rs:3`](../../../../crates/reader-php/src/comments.rs#L3)
- [module `ikarita-reader-php::describe`](describe.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:4`](../../../../crates/reader-php/src/describe.rs#L4)
- [module `ikarita-reader-php::engine`](engine.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/engine.rs:5`](../../../../crates/reader-php/src/engine.rs#L5)
- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:16`](../../../../crates/reader-php/src/entry_points.rs#L16)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/jobs.rs:11`](../../../../crates/reader-php/src/jobs.rs#L11)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line · [`crates/reader-php/src/lines.rs:11`](../../../../crates/reader-php/src/lines.rs#L11)
- [module `ikarita-reader-php::only_types`](only_types.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/only_types.rs:5`](../../../../crates/reader-php/src/only_types.rs#L5)
- [module `ikarita-reader-php::reads`](reads.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/reads.rs:8`](../../../../crates/reader-php/src/reads.rs#L8)
- [module `ikarita-reader-php::request`](request.md) · approximate · 14 relations of parts inside · [`crates/reader-php/src/request/data.rs:12`](../../../../crates/reader-php/src/request/data.rs#L12)
- [module `ikarita-reader-php::require`](require.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/require.rs:2`](../../../../crates/reader-php/src/require.rs#L2)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · `use` line, path in the code, and 14 relations of parts inside · [`crates/reader-php/src/routes.rs:5`](../../../../crates/reader-php/src/routes.rs#L5)
- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line · [`crates/reader-php/src/services.rs:15`](../../../../crates/reader-php/src/services.rs#L15)
- [module `ikarita-reader-php::used`](used.md) · approximate · `use` line · [`crates/reader-php/src/used.rs:7`](../../../../crates/reader-php/src/used.rs#L7)
- [module `ikarita-reader-php::views`](views.md) · approximate · `use` line · [`crates/reader-php/src/views.rs:6`](../../../../crates/reader-php/src/views.rs#L6)

Indirect: 9 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 20 parts inside, 2 related parts outside and 45 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::parse::script`](parse/script.md) · Reads the calls of a file of routes, commands or providers in the order of the code; nothing runs. · uses 4, used by 0
- [module `ikarita-reader-php::parse::walk`](parse/walk.md) · Walks the syntax tree of a PHP file and collects the names, calls, require lines and comments that become lines and descriptions on the map. · uses 15, used by 0

### Row 2

- [module `ikarita-reader-php::parse::annotation`](parse/annotation.md) · Reads the routes that a doc comment of a PHP method or class holds, from before the attributes of PHP 8. · uses 3, used by 1

### Row 3

- [module `ikarita-reader-php::parse::inside`](parse/inside.md) · Reads what each method of a PHP class names: other methods, classes, tables, templates and settings. · uses 4, used by 3
- [module `ikarita-reader-php::parse::members`](parse/members.md) · Takes from a PHP class its methods, its attributes, the views that it names and the texts that name a command. · uses 5, used by 5

### Row 4

- [module `ikarita-reader-php::parse::address`](parse/address.md) · Finds the web addresses in PHP code, which of them a request reaches, and the local addresses with a port. · uses 2, used by 2
- [module `ikarita-reader-php::parse::asks`](parse/asks.md) · What each method does with its objects, in the order of the code: the calls, the relations and the rows, so that the map knows which tables an address reads and writes (35a). · uses 3, used by 2
- [module `ikarita-reader-php::parse::eval`](parse/eval.md) · Gives the value of a PHP expression from its tree, with the constants and the properties that the class of the file declares. · uses 4, used by 4
- [module `ikarita-reader-php::parse::reads`](parse/reads.md) · Finds the paths that PHP code reads, as far as the text of the code fixes them. · uses 2, used by 1

### Row 5

- [module `ikarita-reader-php::parse::calls`](parse/calls.md) · Finds for each call in a PHP method the class of its object, so that a request goes on to one method and not to a complete class. · uses 2, used by 1
- [module `ikarita-reader-php::parse::collect`](parse/collect.md) · Walks a PHP file a second time, only when it can hold an address or a read of a file, and keeps its texts, its calls and the values of its names. · uses 0, used by 3
- [module `ikarita-reader-php::parse::convention`](parse/convention.md) · Finds the words in PHP code that CakePHP resolves by its convention: tables, associations, components and behaviors. · uses 0, used by 1
- [module `ikarita-reader-php::parse::doc`](parse/doc.md) · Decides if a PHPDoc block is a description, and gives its text: a block with only tags, a licence or the name of the class is none. · uses 0, used by 1
- [module `ikarita-reader-php::parse::env`](parse/env.md) · Finds the reads of environment variables in PHP code, and the engine in a PDO address. · uses 0, used by 1
- [module `ikarita-reader-php::parse::errors`](parse/errors.md) · Says how much of a PHP file with a syntax error the map can still trust. · uses 0, used by 2

### Row 6

- [module `ikarita-reader-php::parse::names`](parse/names.md) · Gives each class and function name of a PHP file its full name, by the namespace and the use lines, as PHP does. · uses 0, used by 5
- [module `ikarita-reader-php::parse::path`](parse/path.md) · Reads the path of a require line when its text is fixed, also with __DIR__, dirname and a constant of the file. · uses 0, used by 2
- [module `ikarita-reader-php::parse::setting_names`](parse/setting_names.md) · Finds the names of the settings that a PHP file reads, with Config, Configure or config(), and never their values. · uses 0, used by 2
- [module `ikarita-reader-php::parse::settings`](parse/settings.md) · Reads the settings of a PHP configuration file that returns an array. · uses 0, used by 1
- [module `ikarita-reader-php::parse::value`](parse/value.md) · The value of a PHP expression as data: a text with a mark for each part that is not fixed, a class, a list, a closure, or a chain of calls. · uses 1, used by 5
