---
type: Part
title: "module ikarita-reader-php::routes"
description: "What a route of PHP is: its method, its path and the code that answers it, for the three frameworks."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::routes`

# module `ikarita-reader-php::routes`

- Kind: module
- Code: [`crates/reader-php/src/routes.rs`](../../../../crates/reader-php/src/routes.rs)

## What it does

> What a route of PHP is: its method, its path and the code that answers it, for the three frameworks.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 4 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:1`](../../../../crates/reader-php/src/routes/cake.rs#L1)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 11 relations of parts inside · [`crates/reader-php/src/routes.rs:1`](../../../../crates/reader-php/src/routes.rs#L1)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/routes/laravel.rs:7`](../../../../crates/reader-php/src/routes/laravel.rs#L7)
- [module `ikarita-reader-php::cake`](cake.md) · approximate · 4 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:5`](../../../../crates/reader-php/src/routes/cake.rs#L5)
- [module `ikarita-reader-php::child`](child.md) · approximate · 4 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:6`](../../../../crates/reader-php/src/routes/cake.rs#L6)
- [module `ikarita-reader-php::entries`](entries.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-php/src/routes.rs:3`](../../../../crates/reader-php/src/routes.rs#L3)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes.rs:4`](../../../../crates/reader-php/src/routes.rs#L4)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code, and 14 relations of parts inside · [`crates/reader-php/src/routes.rs:5`](../../../../crates/reader-php/src/routes.rs#L5)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · 5 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:9`](../../../../crates/reader-php/src/routes/cake.rs#L9)
- [module `ikarita-reader-php::run`](run.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:10`](../../../../crates/reader-php/src/routes/cake.rs#L10)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/entry_points.rs:21`](../../../../crates/reader-php/src/entry_points.rs#L21)
- [module `ikarita-reader-php::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/livewire.rs:15`](../../../../crates/reader-php/src/request/livewire.rs#L15)
- [module `ikarita-reader-php::views`](views.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/views.rs:8`](../../../../crates/reader-php/src/views.rs#L8)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 12 related parts outside and 27 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::routes::cake`](routes/cake.md) · Finds the routes of a CakePHP app and of its plugins: the calls of the route builder, and the fallbacks for each action. · uses 8, used by 2
- [module `ikarita-reader-php::routes::laravel`](routes/laravel.md) · Finds the routes of a Laravel app: it follows the route files that the bootstrap file and the providers load. · uses 8, used by 1
- [module `ikarita-reader-php::routes::symfony`](routes/symfony.md) · Finds the routes of a Symfony app: its route files in YAML and PHP, and the folders whose controllers they load. · uses 7, used by 1
