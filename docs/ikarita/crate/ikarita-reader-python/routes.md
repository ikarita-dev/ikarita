---
type: Part
title: "module ikarita-reader-python::routes"
description: "Collects the routes of the Python frameworks and the entries of what the code does not say."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::routes`

# module `ikarita-reader-python::routes`

- Kind: module
- Code: [`crates/reader-python/src/routes.rs`](../../../../crates/reader-python/src/routes.rs)

## What it does

> Collects the routes of the Python frameworks and the entries of what the code does not say.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 6 relations of parts inside · [`crates/reader-python/src/routes.rs:3`](../../../../crates/reader-python/src/routes.rs#L3)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-python/src/routes.rs:5`](../../../../crates/reader-python/src/routes.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-python/src/routes.rs:6`](../../../../crates/reader-python/src/routes.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 7 relations of parts inside · [`crates/reader-python/src/routes.rs:7`](../../../../crates/reader-python/src/routes.rs#L7)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/routes/starts.rs:5`](../../../../crates/reader-python/src/routes/starts.rs#L5)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · 3 relations of parts inside · [`crates/reader-python/src/routes/django.rs:14`](../../../../crates/reader-python/src/routes/django.rs#L14)

Indirect: 7 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::commands`](commands.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/commands/graph.rs:5`](../../../../crates/reader-python/src/commands/graph.rs#L5)
- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-python/src/entry_points.rs:11`](../../../../crates/reader-python/src/entry_points.rs#L11)
- [module `ikarita-reader-python::pages`](pages.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/pages.rs:11`](../../../../crates/reader-python/src/pages.rs#L11)
- [module `ikarita-reader-python::request`](request.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-python/src/request.rs:30`](../../../../crates/reader-python/src/request.rs#L30)

Indirect: 22 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 8 parts inside, 10 related parts outside and 47 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::routes::django`](routes/django.md) · Walks the lists of routes of Django and gives each address to its view. · uses 10, used by 4

### Row 2

- [module `ikarita-reader-python::routes::answers`](routes/answers.md) · Finds the methods of one route and the function or the class that answers it. · uses 4, used by 1
- [module `ikarita-reader-python::routes::drf`](routes/drf.md) · Draws the routes that the routers of Django REST framework make from the view sets. · uses 7, used by 3

### Row 3

- [module `ikarita-reader-python::routes::lists`](routes/lists.md) · Says which routes a list of Django has at the end of its file, so that no address is on the map two times or below a false start. · uses 5, used by 1
- [module `ikarita-reader-python::routes::rules`](routes/rules.md) · Turns the regular expression of an address into a path that a person can read. · uses 1, used by 2
- [module `ikarita-reader-python::routes::starts`](routes/starts.md) · Finds the files where the routes of a Django app start. · uses 4, used by 1
- [module `ikarita-reader-python::routes::views`](routes/views.md) · Finds the code and the methods of a view of Django, also behind decorators and base classes. · uses 3, used by 2
- [module `ikarita-reader-python::routes::web`](routes/web.md) · Draws the routes of FastAPI and Flask, with the prefix of each router and blueprint. · uses 5, used by 5
