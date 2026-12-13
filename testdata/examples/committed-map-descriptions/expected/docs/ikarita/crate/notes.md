---
type: Part
title: "crate notes"
description: "Keeps the notes of a team: what each note says, who wrote it, and when."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `notes`

# crate `notes`

- Kind: crate
- Output: library
- Code: [`src/lib.rs`](../../../src/lib.rs)

## What it does

The `description` in `Cargo.toml`: Keeps the notes of a team: what each note says, who wrote it, and when.

The doc comment:

> The notes of a team, with a heading at each level.
>
> ### One
>
> #### Two
>
> ##### Three
>
> ###### Four
>
> ###### Five
>
> ###### Six
>
> A setext heading
> ================
>
> Text after the headings.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 4 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__notes ["crate notes · library"]
    crate__notes__fence["module fence"]
    crate__notes__html["module html"]
    crate__notes__open_Ufence["module open_fence"]
    crate__notes__yaml["module yaml"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `notes::fence`](notes/fence.md) · Shows a note in a code block. · uses 0, used by 0
- [module `notes::html`](notes/html.md) · Writes a note as HTML. · uses 0, used by 0
- [module `notes::open_fence`](notes/open_fence.md) · Reads a note from a block that the comment does not close. · uses 0, used by 0
- [module `notes::yaml`](notes/yaml.md) · Reads `a:b` and "#x" \ y. · uses 0, used by 0
