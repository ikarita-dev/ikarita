---
type: Part
title: "folder lib/tidy"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [command-line program `tidy-csv`](../../@root.md) › [folder `lib`](../lib.md) › folder `lib/tidy`

# folder `lib/tidy`

- Kind: folder
- Code: [`lib/tidy/csv.rb`](../../../../../lib/tidy/csv.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `exe`](../exe.md) · exact · 2 relations of parts inside · [`exe/tidy-csv:4`](../../../../../exe/tidy-csv#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__exe["folder exe"]:::outside
  ruby_app___Aroot__lib__tidy["folder tidy"]:::this
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib__tidy
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__exe["folder exe"]:::outside
  subgraph ruby_app___Aroot__lib__tidy ["folder tidy"]
    ruby_app___Aroot__lib__tidy__csv_T2erb["Ruby file csv.rb"]
    ruby_app___Aroot__lib__tidy__csv["folder csv"]
  end
  ruby_app___Aroot__lib__tidy__csv_T2erb --> ruby_app___Aroot__lib__tidy__csv
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib__tidy__csv_T2erb
  ruby_app___Aroot__exe -.-> ruby_app___Aroot__lib__tidy__csv
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `lib/tidy/csv.rb`](tidy/csv~2erb.md) · Cleans the rows of a CSV file. · uses 1, used by 1

### Row 2

- [folder `lib/tidy/csv`](tidy/csv.md) · Cleans the rows of a CSV file. · uses 0, used by 2
