---
type: Part
title: "module ikarita-reader-php::request"
description: "The path of a request in a CakePHP app and in a Laravel app (33a, 33b): the way in, the code that answers, the data, the pages and the files for the browser, with the lines between them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::request`

# module `ikarita-reader-php::request`

- Kind: module
- Code: [`crates/reader-php/src/request.rs`](../../../../crates/reader-php/src/request.rs)

## What it does

> The path of a request in a CakePHP app and in a Laravel app (33a, 33b):
> the way in, the code that answers, the data, the pages and the files for
> the browser, with the lines between them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 18 relations of parts inside · [`crates/reader-php/src/request.rs:7`](../../../../crates/reader-php/src/request.rs#L7)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · 9 relations of parts inside · [`crates/reader-php/src/request/data.rs:11`](../../../../crates/reader-php/src/request/data.rs#L11)
- [module `ikarita-reader-php::cake`](cake.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/data/lookup.rs:10`](../../../../crates/reader-php/src/request/data/lookup.rs#L10)
- [module `ikarita-reader-php::child`](child.md) · approximate · 8 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:8`](../../../../crates/reader-php/src/request/layouts.rs#L8)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · 4 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:9`](../../../../crates/reader-php/src/request/layouts.rs#L9)
- [module `ikarita-reader-php::engine`](engine.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/lines.rs:17`](../../../../crates/reader-php/src/request/lines.rs#L17)
- [module `ikarita-reader-php::frameworks`](frameworks.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/stations.rs:9`](../../../../crates/reader-php/src/request/stations.rs#L9)
- [module `ikarita-reader-php::keep`](keep.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/folders.rs:10`](../../../../crates/reader-php/src/request/folders.rs#L10)
- [module `ikarita-reader-php::kinds`](kinds.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/folders.rs:11`](../../../../crates/reader-php/src/request/folders.rs#L11)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · 14 relations of parts inside · [`crates/reader-php/src/request/data.rs:12`](../../../../crates/reader-php/src/request/data.rs#L12)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/request/folders.rs:12`](../../../../crates/reader-php/src/request/folders.rs#L12)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line, and 11 relations of parts inside · [`crates/reader-php/src/request.rs:9`](../../../../crates/reader-php/src/request.rs#L9)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:15`](../../../../crates/reader-php/src/request/livewire.rs#L15)
- [module `ikarita-reader-php::run`](run.md) · approximate · path in the code, and 7 relations of parts inside · [`crates/reader-php/src/request.rs:38`](../../../../crates/reader-php/src/request.rs#L38)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:19`](../../../../crates/reader-php/src/entry_points.rs#L19)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-php/src/facts.rs:21`](../../../../crates/reader-php/src/facts.rs#L21)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:13`](../../../../crates/reader-php/src/jobs.rs#L13)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 15 parts inside, 15 related parts outside and 98 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::data`](request/data.md) · The tables that each method of a CakePHP app and of a Laravel app can read or write, and the methods of the objects that it calls (35a): the types come from the text of the code only. · uses 7, used by 1
- [module `ikarita-reader-php::request::lines`](request/lines.md) · Makes the lines on the path of a request: a route runs code, code shows a page or sends an e-mail, a template includes another one or loads a script, and code uses a setting. · uses 14, used by 0
- [module `ikarita-reader-php::request::not_followed`](request/not_followed.md) · Says in one sentence which addresses the list of a CakePHP or Laravel class can miss, for example the ones that use a table only through an association. · uses 4, used by 1
- [module `ikarita-reader-php::request::objects`](request/objects.md) · Knows the class behind each property, table and component of a CakePHP or Laravel class, and which method a call of it runs. · uses 5, used by 0
- [module `ikarita-reader-php::request::schema`](request/schema.md) · Where the migrations of a PHP app make each table (36b): Laravel (`Schema::create`), CakePHP and Phinx (`$this->table(…)->create()`), and the texts of SQL. · uses 3, used by 0
- [module `ikarita-reader-php::request::way_limits`](request/way_limits.md) · What the way of an address of a CakePHP or Laravel app does not follow (35a): the card of each address says it, also when the map found no gap. · uses 1, used by 1

### Row 2

- [module `ikarita-reader-php::request::steps`](request/steps.md) · Joins the methods of a CakePHP or Laravel app to the methods, templates and settings that they use, each step exact or approximate. · uses 13, used by 5

### Row 3

- [module `ikarita-reader-php::request::shown`](request/shown.md) · Gives the steps from a method to the page that it shows, and from a template to the templates, scripts and styles that it names. · uses 6, used by 2
- [module `ikarita-reader-php::request::templates`](request/templates.md) · Reads which templates and which files for the browser one template of CakePHP or Blade names. · uses 3, used by 2

### Row 4

- [module `ikarita-reader-php::request::folders`](request/folders.md) · Makes the parts of the way in, of the settings and of the folders of templates of a CakePHP app and of a Laravel app. · uses 7, used by 2
- [module `ikarita-reader-php::request::functions`](request/functions.md) · The methods and the functions of the code, with their lines and with the name that a person knows (35a). · uses 2, used by 1
- [module `ikarita-reader-php::request::layouts`](request/layouts.md) · Finds the layout around each page of a CakePHP or Laravel app, also when the code of CakePHP does not name it. · uses 6, used by 5
- [module `ikarita-reader-php::request::livewire`](request/livewire.md) · The components of Livewire in a Laravel app (33b): the class or the Blade file of a name in a template or in a route, and what a component runs when its page shows. · uses 11, used by 3
- [module `ikarita-reader-php::request::settings`](request/settings.md) · Finds the file that gives each setting and each constant of a CakePHP app or a Laravel app. · uses 3, used by 2
- [module `ikarita-reader-php::request::stations`](request/stations.md) · Gives the parts of a CakePHP app and of a Laravel app their stations of a request, each one from a route, a base class or a folder that the framework reads. · uses 8, used by 4
