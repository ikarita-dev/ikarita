---
type: Part
title: "module ikarita-reader-ruby::parse::repair"
description: "Lets the reader see all of a Ruby file that uses one of two valid forms that the grammar refuses: a block argument with no name, and a method of one line that calls with no parentheses."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-ruby`](../../ikarita-reader-ruby.md) › [module `ikarita-reader-ruby::parse`](../parse.md) › module `ikarita-reader-ruby::parse::repair`

# module `ikarita-reader-ruby::parse::repair`

- Kind: module
- Code: [`crates/reader-ruby/src/parse/repair.rs`](../../../../../crates/reader-ruby/src/parse/repair.rs)

## What it does

The description file:

> Lets the reader see all of a Ruby file that uses one of two valid forms that the grammar refuses: a block argument with no name, and a method of one line that calls with no parentheses. It changes the text for a second parse and moves no line.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 6aaed9f. The code changed after this text.

The doc comment:

> Two forms of valid Ruby that the grammar refuses (27a, "A file with an
> error"; D893). Without them the reader would lose the code after them.
> Only a file with an error comes here, and each token keeps its line and
> its column.
>
> - `tag.div id: 1, &`: the block of the method goes on with no name. The
>   comma and the `&` become spaces: they name nothing.
> - `def index = render json: x`: a method of one line whose body is a
>   call with no parentheses. The call gets them: `render(json: x)`.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-ruby::comments`](../comments.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/comments.rs:6`](../../../../../crates/reader-ruby/src/comments.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_ruby__comments["module comments"]:::outside
  crate__ikarita_reader_ruby__parse__repair["module repair"]:::this
  crate__ikarita_reader_ruby__comments -.-> crate__ikarita_reader_ruby__parse__repair
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
