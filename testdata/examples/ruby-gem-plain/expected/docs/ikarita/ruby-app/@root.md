---
type: Part
title: "command-line program tidy-csv"
description: "Reads messy CSV files and writes clean ones."
x-ikarita-format: "1"
---

[Map](../README.md) › command-line program `tidy-csv`

# command-line program `tidy-csv`

- Kind: command-line program
- Code: [`tidy-csv.gemspec`](../../../tidy-csv.gemspec)
- Tags: `thor`

## What it does

The `description` in `tidy-csv.gemspec`: Reads messy CSV files and writes clean ones.

The doc comment:

> Cleans the rows of a CSV file.

Not on the map: 1 test.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot ["command-line program tidy-csv"]
    ruby_app___Aroot__exe["folder exe"]
    ruby_app___Aroot__lib["folder lib"]
  end
  ruby_app___Aroot__exe --> ruby_app___Aroot__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `exe`](@root/exe.md) · No description in the code. · uses 1, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description in the code. · uses 0, used by 1
