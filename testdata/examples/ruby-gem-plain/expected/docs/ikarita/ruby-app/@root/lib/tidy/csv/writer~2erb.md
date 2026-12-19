---
type: Part
title: "Ruby file lib/tidy/csv/writer.rb"
description: "Writes the clean rows."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [command-line program `tidy-csv`](../../../../@root.md) › [folder `lib`](../../../lib.md) › [folder `lib/tidy`](../../tidy.md) › [folder `lib/tidy/csv`](../csv.md) › Ruby file `lib/tidy/csv/writer.rb`

# Ruby file `lib/tidy/csv/writer.rb`

- Kind: Ruby file
- Code: [`lib/tidy/csv/writer.rb`](../../../../../../../lib/tidy/csv/writer.rb)

## What it does

> Writes the clean rows.

## Entry points and pages

None.

## Uses

- [Ruby file `lib/tidy/csv/reader.rb`](reader~2erb.md) · approximate · constant `Reader` · [`lib/tidy/csv/writer.rb:6`](../../../../../../../lib/tidy/csv/writer.rb#L6)

## Used by

- [folder `exe`](../../../exe.md) · approximate · 1 relation of a part inside · [`exe/tidy-csv:6`](../../../../../../../exe/tidy-csv#L6)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__lib__tidy__csv__reader_T2erb["Ruby file reader.rb"]
  ruby_app___Aroot__lib__tidy__csv__writer_T2erb["Ruby file writer.rb"]:::this
  ruby_app___Aroot__exe["folder exe"]:::outside
  ruby_app___Aroot__lib__tidy__csv__writer_T2erb -.-> ruby_app___Aroot__lib__tidy__csv__reader_T2erb
  ruby_app___Aroot__exe -.-> ruby_app___Aroot__lib__tidy__csv__writer_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
