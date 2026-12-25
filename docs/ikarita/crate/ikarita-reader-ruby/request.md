---
type: Part
title: "module ikarita-reader-ruby::request"
description: "The path of a request in a Rails app and in a Rails engine (33f): the way in, the controllers, the models, the views and the files for the browser, with the lines between them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::request`

# module `ikarita-reader-ruby::request`

- Kind: module
- Code: [`crates/reader-ruby/src/request.rs`](../../../../crates/reader-ruby/src/request.rs)

## What it does

> The path of a request in a Rails app and in a Rails engine (33f): the way
> in, the controllers, the models, the views and the files for the browser,
> with the lines between them. The forms are the ones of 33b.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:6`](../../../../crates/reader-ruby/src/request/steps.rs#L6)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 15 relations of parts inside · [`crates/reader-ruby/src/request.rs:7`](../../../../crates/reader-ruby/src/request.rs#L7)
- [module `ikarita-reader-ruby::apps`](apps.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-ruby/src/request.rs:9`](../../../../crates/reader-ruby/src/request.rs#L9)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · 5 relations of parts inside · [`crates/reader-ruby/src/request/lines.rs:15`](../../../../crates/reader-ruby/src/request/lines.rs#L15)
- [module `ikarita-reader-ruby::index`](~69ndex.md) · approximate · 6 relations of parts inside · [`crates/reader-ruby/src/request/pages.rs:12`](../../../../crates/reader-ruby/src/request/pages.rs#L12)
- [module `ikarita-reader-ruby::keep`](keep.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/folders.rs:14`](../../../../crates/reader-ruby/src/request/folders.rs#L14)
- [module `ikarita-reader-ruby::kinds`](kinds.md) · approximate · 5 relations of parts inside · [`crates/reader-ruby/src/request/folders.rs:15`](../../../../crates/reader-ruby/src/request/folders.rs#L15)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · 15 relations of parts inside · [`crates/reader-ruby/src/request/lines.rs:17`](../../../../crates/reader-ruby/src/request/lines.rs#L17)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · 5 relations of parts inside · [`crates/reader-ruby/src/request/folders.rs:16`](../../../../crates/reader-ruby/src/request/folders.rs#L16)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line, and 10 relations of parts inside · [`crates/reader-ruby/src/request.rs:10`](../../../../crates/reader-ruby/src/request.rs#L10)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-ruby/src/request.rs:11`](../../../../crates/reader-ruby/src/request.rs#L11)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-ruby/src/request.rs:12`](../../../../crates/reader-ruby/src/request.rs#L12)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/entry_points.rs:21`](../../../../crates/reader-ruby/src/entry_points.rs#L21)
- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-ruby/src/facts.rs:23`](../../../../crates/reader-ruby/src/facts.rs#L23)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 13 related parts outside and 51 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::request::folders`](request/folders.md) · The folders of a Rails app that a request needs and that hold no kept code (33f): the settings with the file of the routes, the views, and the assets. · uses 8, used by 0
- [module `ikarita-reader-ruby::request::lines`](request/lines.md) · The lines of a request in a Rails app (33f), each with its place in the code: from the routes to the controllers, from the code to the views, from a view to its partials and layouts, and to the files for the browser. · uses 7, used by 1
- [module `ikarita-reader-ruby::request::pages`](request/pages.md) · The view that each action shows (33f): the one that the action names, or the one with the name of the action, as Rails does. · uses 7, used by 0
- [module `ikarita-reader-ruby::request::stations`](request/stations.md) · The stations of a Rails app (33f), each one from a fact: a route that a controller answers, a class of Active Record, a view that a controller shows, a file that a view loads. · uses 6, used by 0
- [module `ikarita-reader-ruby::request::steps`](request/steps.md) · Follows each request of a Rails app from its route to the code and the views that it can use. · uses 12, used by 1

### Row 2

- [module `ikarita-reader-ruby::request::templates`](request/templates.md) · What a view names by a fixed text (33f): the partials that it renders, and the files for the browser that it loads. · uses 4, used by 2
- [module `ikarita-reader-ruby::request::views`](request/views.md) · The views of a Rails app by their names (33f): a name of Rails has no format and no handler, and a relative one is looked for in the folder of the controller, then in the folders of the classes above it. · uses 5, used by 3
