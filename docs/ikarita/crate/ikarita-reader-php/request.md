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

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-php/src/request.rs:7`](../../../../crates/reader-php/src/request.rs#L7)
- [module `ikarita-reader-php::apps`](apps.md) · approximate · 6 relations of parts inside · [`crates/reader-php/src/request/folders.rs:9`](../../../../crates/reader-php/src/request/folders.rs#L9)
- [module `ikarita-reader-php::cake`](cake.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/steps.rs:13`](../../../../crates/reader-php/src/request/steps.rs#L13)
- [module `ikarita-reader-php::child`](child.md) · approximate · 5 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:8`](../../../../crates/reader-php/src/request/layouts.rs#L8)
- [module `ikarita-reader-php::classes`](classes.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:9`](../../../../crates/reader-php/src/request/layouts.rs#L9)
- [module `ikarita-reader-php::engine`](engine.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/request/lines.rs:16`](../../../../crates/reader-php/src/request/lines.rs#L16)
- [module `ikarita-reader-php::frameworks`](frameworks.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/stations.rs:9`](../../../../crates/reader-php/src/request/stations.rs#L9)
- [module `ikarita-reader-php::keep`](keep.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/folders.rs:10`](../../../../crates/reader-php/src/request/folders.rs#L10)
- [module `ikarita-reader-php::kinds`](kinds.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/request/folders.rs:11`](../../../../crates/reader-php/src/request/folders.rs#L11)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/request/layouts.rs:10`](../../../../crates/reader-php/src/request/layouts.rs#L10)
- [module `ikarita-reader-php::parts`](parts.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/request/folders.rs:12`](../../../../crates/reader-php/src/request/folders.rs#L12)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/reader-php/src/request.rs:9`](../../../../crates/reader-php/src/request.rs#L9)
- [module `ikarita-reader-php::run`](run.md) · approximate · path in the code, and 5 relations of parts inside · [`crates/reader-php/src/request.rs:27`](../../../../crates/reader-php/src/request.rs#L27)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:18`](../../../../crates/reader-php/src/entry_points.rs#L18)
- [module `ikarita-reader-php::facts`](facts.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/facts.rs:21`](../../../../crates/reader-php/src/facts.rs#L21)
- [module `ikarita-reader-php::jobs`](jobs.md) · approximate · `use` line · [`crates/reader-php/src/jobs.rs:13`](../../../../crates/reader-php/src/jobs.rs#L13)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 8 parts inside, 14 related parts outside and 60 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::lines`](request/lines.md) · Makes the lines on the path of a request: a route runs code, code shows a page or sends an e-mail, a template includes another one or loads a script, and code uses a setting. · uses 13, used by 0
- [module `ikarita-reader-php::request::shown`](request/shown.md) · Gives the steps from a method to the page that it shows, and from a template to the templates, scripts and styles that it names. · uses 6, used by 2

### Row 2

- [module `ikarita-reader-php::request::folders`](request/folders.md) · Makes the parts of the way in, of the settings and of the folders of templates of a CakePHP app and of a Laravel app. · uses 7, used by 2
- [module `ikarita-reader-php::request::layouts`](request/layouts.md) · Finds the layout around each page of a CakePHP app, also when the code names none. · uses 6, used by 3
- [module `ikarita-reader-php::request::settings`](request/settings.md) · Finds the file that gives each setting and each constant of a CakePHP app or a Laravel app. · uses 3, used by 2
- [module `ikarita-reader-php::request::stations`](request/stations.md) · Gives the parts of a CakePHP app and of a Laravel app their stations of a request, each one from a route, a base class or a folder that the framework reads. · uses 8, used by 2
- [module `ikarita-reader-php::request::steps`](request/steps.md) · Follows the methods of a CakePHP or Laravel app: from a route to the controller, the data and the settings that the method uses. · uses 12, used by 2
- [module `ikarita-reader-php::request::templates`](request/templates.md) · Reads which templates and which files for the browser one template of CakePHP or Blade names. · uses 2, used by 2
