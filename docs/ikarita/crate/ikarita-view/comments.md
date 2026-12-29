---
type: Part
title: "module ikarita-view::comments"
description: "Leaves out the comment lines of the script and the style in each delivery of the page, so a person downloads less and the source keeps its explanations."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-view`](../ikarita-view.md) › module `ikarita-view::comments`

# module `ikarita-view::comments`

- Kind: module
- Code: [`crates/view/src/comments.rs`](../../../../crates/view/src/comments.rs)

## What it does

The description file:

> Leaves out the comment lines of the script and the style in each delivery of the page, so a person downloads less and the source keeps its explanations.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit ab16840. The code changed after this text.

The doc comment:

> The comments of the style and the script stay in the source: each delivery of the page leaves them out (16a, D785).
>
> Only complete lines go: a line of a script that starts with `//`, and in
> a style the lines from one that starts with `/*` to one that ends with
> `*/`. Nothing else changes, so the text stays readable, with its names,
> its indents and its lines. A comment after code on its line stays. The
> tests compare each token of the source with the delivery, so a line in a
> string or a template can never go.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-view::phone`](phone.md) · approximate · `use` line, path in the code · [`crates/view/src/phone.rs:7`](../../../../crates/view/src/phone.rs#L7)
- [module `ikarita-view::served`](served.md) · approximate · path in the code · [`crates/view/src/served.rs:82`](../../../../crates/view/src/served.rs#L82)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_view__comments["module comments"]:::this
  crate__ikarita_view__phone["module phone"]
  crate__ikarita_view__served["module served"]
  crate__ikarita_view__phone -.-> crate__ikarita_view__comments
  crate__ikarita_view__served -.-> crate__ikarita_view__comments
  classDef this stroke-width:3px
```
