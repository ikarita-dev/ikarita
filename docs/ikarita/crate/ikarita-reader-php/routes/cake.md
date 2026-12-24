---
type: Part
title: "module ikarita-reader-php::routes::cake"
description: "Finds the routes of a CakePHP app and of its plugins: the calls of the route builder, and the fallbacks for each action."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../routes.md) › module `ikarita-reader-php::routes::cake`

# module `ikarita-reader-php::routes::cake`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake.rs`](../../../../../crates/reader-php/src/routes/cake.rs)

## What it does

> Finds the routes of a CakePHP app and of its plugins: the calls of the route builder, and the fallbacks for each action.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit e0f4249. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:1`](../../../../../crates/reader-php/src/routes/cake.rs#L1)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:2`](../../../../../crates/reader-php/src/routes/cake.rs#L2)
- [module `ikarita-reader-php::cake`](../cake.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:5`](../../../../../crates/reader-php/src/routes/cake.rs#L5)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:6`](../../../../../crates/reader-php/src/routes/cake.rs#L6)
- [module `ikarita-reader-php::entries`](../entries.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:7`](../../../../../crates/reader-php/src/routes/cake.rs#L7)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:8`](../../../../../crates/reader-php/src/routes/cake.rs#L8)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:9`](../../../../../crates/reader-php/src/routes/cake.rs#L9)
- [module `ikarita-reader-php::run`](../run.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake.rs:10`](../../../../../crates/reader-php/src/routes/cake.rs#L10)

## Used by

- [module `ikarita-reader-php::entry_points`](../entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:19`](../../../../../crates/reader-php/src/entry_points.rs#L19)
- [module `ikarita-reader-php::views`](../views.md) · approximate · `use` line · [`crates/reader-php/src/views.rs:9`](../../../../../crates/reader-php/src/views.rs#L9)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 6 related parts outside and 23 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::routes::cake::connect`](cake/connect.md) · Keeps each route that a CakePHP route file connects, with its path, its target, its options and its place in the code. · uses 5, used by 0
- [module `ikarita-reader-php::routes::cake::expand`](cake/expand.md) · Turns the connected routes of a CakePHP app into the routes of the map: one for each controller and each action that a key such as :controller can name. · uses 5, used by 0
- [module `ikarita-reader-php::routes::cake::resources`](cake/resources.md) · Gives the routes of a resource of CakePHP, with its options and the routes inside one item. · uses 5, used by 0

### Row 2

- [module `ikarita-reader-php::routes::cake::controllers`](cake/controllers.md) · Lists the controllers of a CakePHP app with the actions that a fallback route can reach. · uses 3, used by 1
- [module `ikarita-reader-php::routes::cake::limits`](cake/limits.md) · Reads what the options of a CakePHP route let it answer: the patterns of its keys, its host and its list of controllers or actions. · uses 1, used by 2
- [module `ikarita-reader-php::routes::cake::scope`](cake/scope.md) · Holds what the scopes, prefixes and plugins around a route of CakePHP give it, and how its route class writes a name. · uses 2, used by 2
- [module `ikarita-reader-php::routes::cake::template`](cake/template.md) · Reads the keys in the path of a CakePHP route ({id}, or :id before CakePHP 5) and says which route answers a path first. · uses 2, used by 2
