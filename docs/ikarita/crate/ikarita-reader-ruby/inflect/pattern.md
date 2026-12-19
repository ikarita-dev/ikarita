---
type: Part
title: "module ikarita-reader-ruby::inflect::pattern"
description: "The small form of the regular expressions of the inflection rules of Active Support (27e, D414): literals, groups with `|`, `(?:…)`, classes `[…]` and `[^…]`, `?` after a group, `^` and `$`, always case insensitive."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::inflect`](../inflect.md) › module `ikarita-reader-ruby::inflect::pattern`

# module `ikarita-reader-ruby::inflect::pattern`

- Kind: module
- Code: [`crates/reader-ruby/src/inflect/pattern.rs`](../../../../../crates/reader-ruby/src/inflect/pattern.rs)

## What it does

> The small form of the regular expressions of the inflection rules of
> Active Support (27e, D414): literals, groups with `|`, `(?:…)`,
> classes `[…]` and `[^…]`, `?` after a group, `^` and `$`, always case
> insensitive. Each rule of Rails fits this form. Because no part
> repeats more than once, a pattern expands into a short list of plain
> sequences, and the first sequence that matches at the first position
> is the match of Ruby (`String#sub`).

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.
