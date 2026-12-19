---
type: Part
title: "folder exe"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `tidy-csv`](../@root.md) › folder `exe`

# folder `exe`

- Kind: folder
- Code: [`exe/tidy-csv`](../../../../exe/tidy-csv)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [folder `lib`](lib.md) · exact · 2 relations of parts inside · [`exe/tidy-csv:4`](../../../../exe/tidy-csv#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__exe["folder exe"]:::this
  ruby_app___Aroot__lib["folder lib"]
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__lib["folder lib"]:::outside
  subgraph ruby_app___Aroot__exe ["folder exe"]
    ruby_app___Aroot__exe__tidy_T2dcsv["Ruby file tidy-csv"]
  end
  ruby_app___Aroot__exe__tidy_T2dcsv --> ruby_app___Aroot__lib
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `exe/tidy-csv`](exe/tidy~2dcsv.md) · The command tidy-csv. · uses 1, used by 0
