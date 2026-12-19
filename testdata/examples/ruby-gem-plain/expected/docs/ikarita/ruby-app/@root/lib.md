---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [command-line program `tidy-csv`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/tidy/csv.rb`](../../../../lib/tidy/csv.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `exe`](exe.md) · exact · 2 relations of parts inside · [`exe/tidy-csv:4`](../../../../exe/tidy-csv#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__exe["folder exe"]
  ruby_app___Aroot__lib["folder lib"]:::this
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__exe["folder exe"]:::outside
  subgraph ruby_app___Aroot__lib ["folder lib"]
    ruby_app___Aroot__lib__tidy["folder tidy"]
  end
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib__tidy
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `lib/tidy`](lib/tidy.md) · No description in the code. · uses 0, used by 1
