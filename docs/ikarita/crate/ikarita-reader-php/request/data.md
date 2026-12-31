---
type: Part
title: "module ikarita-reader-php::request::data"
description: "The tables that each method of a CakePHP app and of a Laravel app can read or write, and the methods of the objects that it calls (35a): the types come from the text of the code only."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::data`

# module `ikarita-reader-php::request::data`

- Kind: module
- Code: [`crates/reader-php/src/request/data.rs`](../../../../../crates/reader-php/src/request/data.rs)

## What it does

> The tables that each method of a CakePHP app and of a Laravel app can read or write, and the methods of the objects that it calls (35a): the types come from the text of the code only.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/request/data.rs:7`](../../../../../crates/reader-php/src/request/data.rs#L7)
- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data.rs:11`](../../../../../crates/reader-php/src/request/data.rs#L11)
- [module `ikarita-reader-php::cake`](../cake.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/request/data/lookup.rs:10`](../../../../../crates/reader-php/src/request/data/lookup.rs#L10)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-php/src/request/data.rs:12`](../../../../../crates/reader-php/src/request/data.rs#L12)
- [module `ikarita-reader-php::request::layouts`](layouts.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/request/data.rs:9`](../../../../../crates/reader-php/src/request/data.rs#L9)
- [module `ikarita-reader-php::request::stations`](stations.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/data/lookup.rs:6`](../../../../../crates/reader-php/src/request/data/lookup.rs#L6)
- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/request/data.rs:10`](../../../../../crates/reader-php/src/request/data.rs#L10)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/steps.rs:9`](../../../../../crates/reader-php/src/request/steps.rs#L9)

Indirect: 7 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 8 parts inside, 6 related parts outside and 25 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::data::cake`](data/cake.md) · The calls of CakePHP that read and write a table (35a). · uses 3, used by 0
- [module `ikarita-reader-php::request::data::follow`](data/follow.md) · The values of one method, in the order of its code, and the result of a method that it calls (35a). · uses 4, used by 0
- [module `ikarita-reader-php::request::data::joins`](data/joins.md) · The tables that a query reads together with its own one: the joins, the associations of CakePHP and the relations of Laravel, with the table between two (35a). · uses 3, used by 0
- [module `ikarita-reader-php::request::data::models`](data/models.md) · Finds the table of each model of a CakePHP or Laravel app, for the table names on the box of the models. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-php::request::data::lookup`](data/lookup.md) · The classes, their tables and their properties (35a). · uses 6, used by 2

### Row 3

- [module `ikarita-reader-php::request::data::here`](data/here.md) · The method that the reader follows now, and what it finds there: tables, steps and queries with no name (35a). · uses 2, used by 1
- [module `ikarita-reader-php::request::data::laravel`](data/laravel.md) · The calls of Laravel that read and write a table (35a). · uses 3, used by 2
- [module `ikarita-reader-php::request::data::names`](data/names.md) · The name of a table from the name of a class, as CakePHP and Laravel make it (35a). · uses 1, used by 6
