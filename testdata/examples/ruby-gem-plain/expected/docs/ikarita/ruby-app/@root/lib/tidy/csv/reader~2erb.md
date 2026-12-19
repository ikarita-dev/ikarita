---
type: Part
title: "Ruby file lib/tidy/csv/reader.rb"
description: "Reads the rows of a file, also with a broken quote."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [command-line program `tidy-csv`](../../../../@root.md) › [folder `lib`](../../../lib.md) › [folder `lib/tidy`](../../tidy.md) › [folder `lib/tidy/csv`](../csv.md) › Ruby file `lib/tidy/csv/reader.rb`

# Ruby file `lib/tidy/csv/reader.rb`

- Kind: Ruby file
- Code: [`lib/tidy/csv/reader.rb`](../../../../../../../lib/tidy/csv/reader.rb)

## What it does

> Reads the rows of a file, also with a broken quote.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Ruby file `lib/tidy/csv.rb`](../csv~2erb.md) · exact · import · [`lib/tidy/csv.rb:3`](../../../../../../../lib/tidy/csv.rb#L3)
- [Ruby file `lib/tidy/csv/writer.rb`](writer~2erb.md) · approximate · constant `Reader` · [`lib/tidy/csv/writer.rb:6`](../../../../../../../lib/tidy/csv/writer.rb#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__lib__tidy__csv_T2erb["Ruby file csv.rb"]:::outside
  ruby_app___Aroot__lib__tidy__csv__reader_T2erb["Ruby file reader.rb"]:::this
  ruby_app___Aroot__lib__tidy__csv__writer_T2erb["Ruby file writer.rb"]
  ruby_app___Aroot__lib__tidy__csv_T2erb --> ruby_app___Aroot__lib__tidy__csv__reader_T2erb
  ruby_app___Aroot__lib__tidy__csv__writer_T2erb -.-> ruby_app___Aroot__lib__tidy__csv__reader_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
