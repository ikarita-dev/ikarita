---
type: Part
title: "folder engines/reports/lib/reports"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `engines/reports`](../../engines-reports.md) › [folder `engines/reports/lib`](../lib.md) › folder `engines/reports/lib/reports`

# folder `engines/reports/lib/reports`

- Kind: folder
- Code: [`engines/reports/lib/reports/engine.rb`](../../../../../engines/reports/lib/reports/engine.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

- [Ruby file `engines/reports/lib/reports.rb`](reports~2erb.md) · approximate · 1 relation of a part inside · [`engines/reports/lib/reports/engine.rb:3`](../../../../../engines/reports/lib/reports/engine.rb#L3)

## Used by

- [Ruby file `engines/reports/lib/reports.rb`](reports~2erb.md) · exact · 1 relation of a part inside · [`engines/reports/lib/reports.rb:1`](../../../../../engines/reports/lib/reports.rb#L1)

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__lib__reports_T2erb["Ruby file reports.rb"]
  ruby_app__engines_reports__lib__reports["folder reports"]:::this
  ruby_app__engines_reports__lib__reports_T2erb --> ruby_app__engines_reports__lib__reports
  ruby_app__engines_reports__lib__reports -.-> ruby_app__engines_reports__lib__reports_T2erb
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__engines_reports__lib__reports_T2erb["Ruby file reports.rb"]:::outside
  subgraph ruby_app__engines_reports__lib__reports ["folder reports"]
    ruby_app__engines_reports__lib__reports__engine_T2erb["Ruby file engine.rb"]
  end
  ruby_app__engines_reports__lib__reports_T2erb --> ruby_app__engines_reports__lib__reports__engine_T2erb
  ruby_app__engines_reports__lib__reports__engine_T2erb -.-> ruby_app__engines_reports__lib__reports_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `engines/reports/lib/reports/engine.rb`](reports/engine~2erb.md) · No description in the code. · uses 1, used by 1
