---
type: Part
title: "module ikarita-reader-ruby::request::steps"
description: "Follows each request of a Rails app from its route to the code and the views that it can use."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../request.md) › module `ikarita-reader-ruby::request::steps`

# module `ikarita-reader-ruby::request::steps`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps.rs`](../../../../../crates/reader-ruby/src/request/steps.rs)

## What it does

The description file:

> Follows each request of a Rails app from its route to the code and the views that it can use. Gives these steps to the core for the addresses to check.

Written by claude-code/claude-opus-5-6 on 2026-12-26, for commit 806d79d. The code changed after this text.

The doc comment:

> The steps of each request of a Rails app, from its route to the methods,
> the callbacks, the models and the views that it uses (33h).

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:6`](../../../../../crates/reader-ruby/src/request/steps.rs#L6)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 10 relations of parts inside · [`crates/reader-ruby/src/request/steps.rs:7`](../../../../../crates/reader-ruby/src/request/steps.rs#L7)
- [module `ikarita-reader-ruby::child`](../child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps.rs:12`](../../../../../crates/reader-ruby/src/request/steps.rs#L12)
- [module `ikarita-reader-ruby::index`](../~69ndex.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-ruby/src/request/steps.rs:13`](../../../../../crates/reader-ruby/src/request/steps.rs#L13)
- [module `ikarita-reader-ruby::kinds`](../kinds.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:152`](../../../../../crates/reader-ruby/src/request/steps.rs#L152)
- [module `ikarita-reader-ruby::parse`](../parse.md) · approximate · `use` line, and 10 relations of parts inside · [`crates/reader-ruby/src/request/steps.rs:14`](../../../../../crates/reader-ruby/src/request/steps.rs#L14)
- [module `ikarita-reader-ruby::parts`](../parts.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:152`](../../../../../crates/reader-ruby/src/request/steps.rs#L152)
- [module `ikarita-reader-ruby::paths`](../paths.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-ruby/src/request/steps.rs:15`](../../../../../crates/reader-ruby/src/request/steps.rs#L15)
- [module `ikarita-reader-ruby::request::templates`](templates.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/request/steps.rs:9`](../../../../../crates/reader-ruby/src/request/steps.rs#L9)
- [module `ikarita-reader-ruby::request::views`](views.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:10`](../../../../../crates/reader-ruby/src/request/steps.rs#L10)
- [module `ikarita-reader-ruby::run`](../run.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps.rs:16`](../../../../../crates/reader-ruby/src/request/steps.rs#L16)
- [module `ikarita-reader-ruby::word`](../word.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps.rs:17`](../../../../../crates/reader-ruby/src/request/steps.rs#L17)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](../facts.md) · approximate · path in the code · [`crates/reader-ruby/src/facts.rs:302`](../../../../../crates/reader-ruby/src/facts.rs#L302)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 7 parts inside, 8 related parts outside and 24 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::request::steps::callbacks`](steps/callbacks.md) · The callbacks of the controllers (33h): the methods that run around each action, with `only:`, `except:` and the skips, and the handlers of errors. · uses 4, used by 1
- [module `ikarita-reader-ruby::request::steps::limits`](steps/limits.md) · What the steps of a Rails app leave out (33h): a person who reads the addresses of a class must know that one can be missing. · uses 4, used by 0
- [module `ikarita-reader-ruby::request::steps::shown`](steps/shown.md) · The views that the code shows (33h), from the method that shows each one. · uses 2, used by 0

### Row 2

- [module `ikarita-reader-ruby::request::steps::follow`](steps/follow.md) · Follows each chain of calls (33h): from a constant, a name or `self` to the file of the class, and from there through the methods and the associations. · uses 9, used by 2

### Row 3

- [module `ikarita-reader-ruby::request::steps::classes`](steps/classes.md) · The classes of a Rails app by their files (33h): the class above, the modules in it, and the file that has a method. · uses 3, used by 3
- [module `ikarita-reader-ruby::request::steps::names`](steps/names.md) · The names that Rails gives to its own methods (33h): what a call of a model gives, and which calls save a record. · uses 0, used by 1
- [module `ikarita-reader-ruby::request::steps::overridden`](steps/overridden.md) · The methods that a class has too when a class above or a module has them (33h): one counts for each use of the class only when some code calls it with no word on which class it is. · uses 2, used by 1
