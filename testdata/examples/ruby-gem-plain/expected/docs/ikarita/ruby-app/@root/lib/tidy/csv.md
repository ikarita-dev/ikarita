---
type: Part
title: "folder lib/tidy/csv"
description: "Cleans the rows of a CSV file."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [command-line program `tidy-csv`](../../../@root.md) › [folder `lib`](../../lib.md) › [folder `lib/tidy`](../tidy.md) › folder `lib/tidy/csv`

# folder `lib/tidy/csv`

- Kind: folder
- Code: [`lib/tidy/csv/reader.rb`](../../../../../../lib/tidy/csv/reader.rb)

## What it does

> Cleans the rows of a CSV file.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Ruby file `lib/tidy/csv.rb`](csv~2erb.md) · exact · 2 relations of parts inside · [`lib/tidy/csv.rb:3`](../../../../../../lib/tidy/csv.rb#L3)
- [folder `exe`](../../exe.md) · approximate · 1 relation of a part inside · [`exe/tidy-csv:6`](../../../../../../exe/tidy-csv#L6)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__lib__tidy__csv_T2erb["Ruby file csv.rb"]
  ruby_app___Aroot__exe["folder exe"]:::outside
  ruby_app___Aroot__lib__tidy__csv["folder csv"]:::this
  ruby_app___Aroot__lib__tidy__csv_T2erb --> ruby_app___Aroot__lib__tidy__csv
  ruby_app___Aroot__exe -.-> ruby_app___Aroot__lib__tidy__csv
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__lib__tidy__csv_T2erb["Ruby file csv.rb"]:::outside
  ruby_app___Aroot__exe["folder exe"]:::outside
  subgraph ruby_app___Aroot__lib__tidy__csv ["folder csv"]
    ruby_app___Aroot__lib__tidy__csv__reader_T2erb["Ruby file reader.rb"]
    ruby_app___Aroot__lib__tidy__csv__version_T2erb["Ruby file version.rb"]
    ruby_app___Aroot__lib__tidy__csv__writer_T2erb["Ruby file writer.rb"]
  end
  ruby_app___Aroot__lib__tidy__csv_T2erb --> ruby_app___Aroot__lib__tidy__csv__reader_T2erb
  ruby_app___Aroot__lib__tidy__csv_T2erb --> ruby_app___Aroot__lib__tidy__csv__version_T2erb
  ruby_app___Aroot__lib__tidy__csv__writer_T2erb -.-> ruby_app___Aroot__lib__tidy__csv__reader_T2erb
  ruby_app___Aroot__exe -.-> ruby_app___Aroot__lib__tidy__csv__writer_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `lib/tidy/csv/version.rb`](csv/version~2erb.md) · No description in the code. · uses 0, used by 1
- [Ruby file `lib/tidy/csv/writer.rb`](csv/writer~2erb.md) · Writes the clean rows. · uses 1, used by 1

### Row 2

- [Ruby file `lib/tidy/csv/reader.rb`](csv/reader~2erb.md) · Reads the rows of a file, also with a broken quote. · uses 0, used by 2
