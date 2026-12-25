---
type: Part
title: "module ikarita-reader-ruby::request::steps::follow"
description: "Follows each chain of calls (33h): from a constant, a name or `self` to the file of the class, and from there through the methods and the associations."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-ruby`](../../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::request`](../../request.md) › [module `ikarita-reader-ruby::request::steps`](../steps.md) › module `ikarita-reader-ruby::request::steps::follow`

# module `ikarita-reader-ruby::request::steps::follow`

- Kind: module
- Code: [`crates/reader-ruby/src/request/steps/follow.rs`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs)

## What it does

> Follows each chain of calls (33h): from a constant, a name or `self` to
> the file of the class, and from there through the methods and the
> associations. A class that only a name suggests is approximate.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L8)
- [module `ikarita-reader-ruby::index`](../../~69ndex.md) · approximate · 1 relation of a part inside · [`crates/reader-ruby/src/request/steps/follow/by_rule.rs:8`](../../../../../../crates/reader-ruby/src/request/steps/follow/by_rule.rs#L8)
- [module `ikarita-reader-ruby::parse`](../../parse.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow.rs:12`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L12)
- [module `ikarita-reader-ruby::paths`](../../paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-ruby/src/request/steps/follow.rs:13`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L13)
- [module `ikarita-reader-ruby::request::steps::classes`](classes.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/follow.rs#L10)
- [module `ikarita-reader-ruby::request::steps::names`](names.md) · approximate · 2 relations of parts inside · [`crates/reader-ruby/src/request/steps/follow/calls.rs:7`](../../../../../../crates/reader-ruby/src/request/steps/follow/calls.rs#L7)

## Used by

- [module `ikarita-reader-ruby::request::steps::callbacks`](callbacks.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/callbacks.rs:10`](../../../../../../crates/reader-ruby/src/request/steps/callbacks.rs#L10)
- [module `ikarita-reader-ruby::request::steps::shown`](shown.md) · approximate · `use` line · [`crates/reader-ruby/src/request/steps/shown.rs:6`](../../../../../../crates/reader-ruby/src/request/steps/shown.rs#L6)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 5 parts inside, 6 related parts outside and 19 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-ruby::request::steps::follow::above`](follow/above.md) · What `super` runs (33h): the method with the same name in a module of the class, in a class above, or in a class above one with the module. · uses 3, used by 0
- [module `ikarita-reader-ruby::request::steps::follow::by_rule`](follow/by_rule.md) · The calls that name a file by a rule of Rails or of a gem (33h): `render @repairs` and `authorize @repair`. · uses 4, used by 0
- [module `ikarita-reader-ruby::request::steps::follow::calls`](follow/calls.md) · What a call does on a value (33h): the method that runs, the events of a record, and the value that the call gives. · uses 4, used by 0
- [module `ikarita-reader-ruby::request::steps::follow::events`](follow/events.md) · What happens to a record (33h): the callbacks, the validators and the records that go away with it, by the event that runs them. · uses 4, used by 0
- [module `ikarita-reader-ruby::request::steps::follow::held`](follow/held.md) · What a name holds (33h): a local name, `@repair`, a helper, or the model that the name suggests. · uses 4, used by 0
