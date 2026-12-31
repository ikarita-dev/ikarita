---
type: Part
title: "crate ikarita-reader-php"
description: "The PHP reader: the Laravel, Symfony and CakePHP apps, the Composer packages and the PHP websites of a repository, their folders and files, and the class names between them."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-reader-php`

# crate `ikarita-reader-php`

- Kind: crate
- Output: library
- Code: [`crates/reader-php/src/lib.rs`](../../../crates/reader-php/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The PHP reader: the Laravel, Symfony and CakePHP apps, the Composer packages and the PHP websites of a repository, their folders and files, and the class names between them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](ikarita-jsonc.md) · exact · Cargo dependency, and 6 relations of parts inside · [`crates/reader-php/Cargo.toml:11`](../../../crates/reader-php/Cargo.toml#L11)
- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, `use` line, path in the code, and 58 relations of parts inside · [`crates/reader-php/Cargo.toml:12`](../../../crates/reader-php/Cargo.toml#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency · [`Cargo.toml:85`](../../../Cargo.toml#L85)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_jsonc("crate ikarita-jsonc · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::this
  crate__ikarita --> crate__ikarita_reader_php
  crate__ikarita_reader_php --> crate__ikarita_jsonc
  crate__ikarita_reader_php --> crate__ikarita_model
  classDef this stroke-width:3px
```

## Inside

This part has 31 parts inside, 2 related parts outside and 177 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::comments`](ikarita-reader-php/comments.md) · Finds the comments of a PHP file for the hash of its code; attributes, HTML and the annotations that a tool reads stay code. · uses 2, used by 0
- [module `ikarita-reader-php::facts`](ikarita-reader-php/facts.md) · Puts together what the PHP reader gives to the map: the parts, the files that no part owns, and what the map did not look for. · uses 15, used by 0

### Row 2

- [module `ikarita-reader-php::entry_points`](ikarita-reader-php/entry_points.md) · Puts the routes of a PHP app on the files that answer them, at the line of the method, with the page that each route shows. · uses 15, used by 1

### Row 3

- [module `ikarita-reader-php::commands`](ikarita-reader-php/commands.md) · Finds the commands of a PHP app and their names: a signature of Laravel, an attribute of Symfony, or a command class of CakePHP. · uses 4, used by 1
- [module `ikarita-reader-php::views`](ikarita-reader-php/views.md) · Finds the templates and the Inertia pages that a PHP file shows, by the name in its code and the folders of the framework. · uses 7, used by 2

### Row 4

- [module `ikarita-reader-php::apps`](ikarita-reader-php/apps.md) · Finds the PHP Apps of a repository: Laravel, Symfony and CakePHP apps, Composer packages, and websites with no composer.json. · uses 5, used by 15
- [module `ikarita-reader-php::child`](ikarita-reader-php/child.md) · Parses the PHP files in the parse child and refuses a file over a limit, so that one bad file never stops the map. · uses 2, used by 13
- [module `ikarita-reader-php::reads`](ikarita-reader-php/reads.md) · Gives the paths that a PHP app reads as facts for the content folders, without the folders that the app writes or the framework reads. · uses 8, used by 1

### Row 5

- [module `ikarita-reader-php::jobs`](ikarita-reader-php/jobs.md) · Makes the jobs of a PHP app from the schedules that its code declares, with the file or the app that each one runs. · uses 8, used by 3
- [module `ikarita-reader-php::parse`](ikarita-reader-php/parse.md) · Gives what the map takes from one PHP file: its classes with their descriptions, the class names and functions that it uses, and its require lines. · uses 2, used by 18

### Row 6

- [module `ikarita-reader-php::classes`](ikarita-reader-php/classes.md) · Finds the kept file of a PHP class for the routes, the views, the commands and the jobs of an app. · uses 5, used by 4
- [module `ikarita-reader-php::request`](ikarita-reader-php/request.md) · The path of a request in a CakePHP app and in a Laravel app (33a, 33b): the way in, the code that answers, the data, the pages and the files for the browser, with the lines between them. · uses 14, used by 3

### Row 7

- [module `ikarita-reader-php::index`](ikarita-reader-php/~69ndex.md) · Finds the file of a PHP class or function by its name, in the order in which Composer looks. · uses 3, used by 2
- [module `ikarita-reader-php::lines`](ikarita-reader-php/lines.md) · Draws the lines between PHP files: class names, function calls, require lines and the packages of the repository. · uses 11, used by 2
- [module `ikarita-reader-php::parts`](ikarita-reader-php/parts.md) · Makes the parts of the map from the PHP Apps: each App, its folders, its files and its static folder. · uses 10, used by 6
- [module `ikarita-reader-php::routes`](ikarita-reader-php/routes.md) · What a route of PHP is: its method, its path and the code that answers it, for the three frameworks. · uses 10, used by 3

### Row 8

- [module `ikarita-reader-php::run`](ikarita-reader-php/run.md) · Runs the PHP reader up to the kept files: finds the Apps, parses their files, and drops an App that keeps none. · uses 7, used by 12
- [module `ikarita-reader-php::services`](ikarita-reader-php/services.md) · Gives the outside services, databases and environment variables of the PHP apps to the catalog join. · uses 12, used by 3

### Row 9

- [module `ikarita-reader-php::describe`](ikarita-reader-php/describe.md) · Takes the description of a PHP file or App from its code, and refuses the texts of a framework skeleton. · uses 4, used by 1
- [module `ikarita-reader-php::only_types`](ikarita-reader-php/only_types.md) · The files of CakePHP and of Laravel that only name a type of the database code (33i): an entity, a rule, the type of a query or of a model. · uses 2, used by 1
- [module `ikarita-reader-php::used`](ikarita-reader-php/used.md) · Finds the packages that one PHP file uses: by the namespace of a class, a function that opens a database, or a PDO address. · uses 5, used by 2

### Row 10

- [module `ikarita-reader-php::cake`](ikarita-reader-php/cake.md) · Turns a word such as fetchTable('Orders') into the class that CakePHP finds for it. · uses 3, used by 7
- [module `ikarita-reader-php::composer`](ikarita-reader-php/composer.md) · Reads a composer.json: the name, the description, the packages, and the autoload map that says in which file each class is. · uses 2, used by 4
- [module `ikarita-reader-php::engine`](ikarita-reader-php/engine.md) · Finds the engine of the database of a PHP app: from its configuration, its extensions, the example of the environment, or a default. · uses 6, used by 3
- [module `ikarita-reader-php::frameworks`](ikarita-reader-php/frameworks.md) · The known folders of Laravel, Symfony and CakePHP with the word that a developer of the framework uses. · uses 2, used by 2
- [module `ikarita-reader-php::keep`](ikarita-reader-php/keep.md) · Decides which PHP files are on the map: the code that Composer loads, without tests, migrations, configuration and built files. · uses 4, used by 6
- [module `ikarita-reader-php::require`](ikarita-reader-php/require.md) · Finds the file that a require line of PHP reaches. · uses 3, used by 1

### Row 11

- [module `ikarita-reader-php::entries`](ikarita-reader-php/entries.md) · The texts of what the PHP reader did not look for, or could not read, with their places. · uses 2, used by 7
- [module `ikarita-reader-php::kinds`](ikarita-reader-php/kinds.md) · Names the kinds of part of the PHP reader: an App, a folder and a file, with the word of each framework. · uses 1, used by 8
- [module `ikarita-reader-php::paths`](ikarita-reader-php/paths.md) · The path helpers of the PHP reader: the folder and the name of a file, a path from a folder, and which files are PHP code. · uses 1, used by 19
- [module `ikarita-reader-php::word`](ikarita-reader-php/word.md) · Gives each PHP App its word, for example Laravel app, its output and its tags. · uses 2, used by 1
