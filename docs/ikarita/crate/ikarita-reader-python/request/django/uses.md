---
type: Part
title: "module ikarita-reader-python::request::django::uses"
description: "Says what one function reads and writes with the models of Django, and which methods it runs."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::uses`

# module `ikarita-reader-python::request::django::uses`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses.rs`](../../../../../../crates/reader-python/src/request/django/uses.rs)

## What it does

The description file:

> Says what one function reads and writes with the models of Django, and which methods it runs.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> What a function reads and writes with the models of Django (33m, D1156),
> and the methods that it runs.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:7`](../../../../../../crates/reader-python/src/request/django/uses.rs#L7)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, and 11 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:9`](../../../../../../crates/reader-python/src/request/django/uses.rs#L9)
- [module `ikarita-reader-python::request::django::classes`](classes.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:11`](../../../../../../crates/reader-python/src/request/django/uses.rs#L11)
- [module `ikarita-reader-python::request::django::kinds`](kinds.md) · approximate · `use` line, path in the code, and 8 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:12`](../../../../../../crates/reader-python/src/request/django/uses.rs#L12)
- [module `ikarita-reader-python::request::django::signals`](signals.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/django/uses.rs:13`](../../../../../../crates/reader-python/src/request/django/uses.rs#L13)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 10 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:10`](../../../../../../crates/reader-python/src/request/django/uses.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 12 parts inside, 6 related parts outside and 50 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::django::uses::forms`](uses/forms.md) · What a form of Django and a serializer of its REST framework read and write by themselves: the rows of a choice, a serializer inside another one, and the row of `save()`. · uses 5, used by 0
- [module `ikarita-reader-python::request::django::uses::gives`](uses/gives.md) · The values that a view gives to its form: `kwargs["timer"] = …` in `get_form_kwargs`. · uses 5, used by 0
- [module `ikarita-reader-python::request::django::uses::held`](uses/held.md) · A form asks if the table has its row: `if self.instance.pk` (D1161). · uses 5, used by 0
- [module `ikarita-reader-python::request::django::uses::holds`](uses/holds.md) · The lines of a function that a request does not run: they are for another action of the view, or only for a new row (D1159). · uses 5, used by 0
- [module `ikarita-reader-python::request::django::uses::lookups`](uses/lookups.md) · Finds the tables that a query of Django joins, from the names in filter, select_related and the others. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::uses::others`](uses/others.md) · The other rows of the row of a form: the tags of an item. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-python::request::django::uses::signed`](uses/signed.md) · The decorators of a view that ask who the user is: `@login_required`. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::uses::views`](uses/views.md) · What Django and its REST framework do by themselves in a view that is a class (33m, D1155): the methods that they call, and the rows that they read and write. · uses 7, used by 0
- [module `ikarita-reader-python::request::django::uses::writes`](uses/writes.md) · Finds the calls that change rows in a Django app: save, create, update, delete, a relation, a form and login. · uses 5, used by 0

### Row 3

- [module `ikarita-reader-python::request::django::uses::calls`](uses/calls.md) · What each method of Django and of its REST framework calls and does in a view that is a class: `get` of a `DetailView` runs `get_object` (D1155). · uses 1, used by 2
- [module `ikarita-reader-python::request::django::uses::flags`](uses/flags.md) · A flag that a call turns off: `revision.activate(update_db=False)` does not run the lines of `if update_db` (D1160). · uses 4, used by 2
- [module `ikarita-reader-python::request::django::uses::starts`](uses/starts.md) · The start of a query of Django, and the last call of its chain: it says if the query reads its rows (33m). · uses 4, used by 1
