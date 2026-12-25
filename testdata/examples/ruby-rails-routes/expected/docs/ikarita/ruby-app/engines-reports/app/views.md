---
type: Part
title: "templates engines/reports/app/views"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails engine `engines/reports`](../../engines-reports.md) › [folder `engines/reports/app`](../app.md) › templates `engines/reports/app/views`

# templates `engines/reports/app/views`

- Kind: templates
- Code: [`engines/reports/app/views/`](../../../../../engines/reports/app/views/)

## What it does

- Files: `1 .erb`
- Folders: `reports`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `engines/reports/app/controllers`](controllers.md) · exact · 1 relation of a part inside · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__app__controllers["Rails controllers controllers"]
  ruby_app__engines_reports__app__views["templates views"]:::this
  ruby_app__engines_reports__app__controllers --> ruby_app__engines_reports__app__views
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__engines_reports__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__engines_reports__app__views ["templates views"]
    ruby_app__engines_reports__app__views__reports["templates reports"]
  end
  ruby_app__engines_reports__app__controllers --> ruby_app__engines_reports__app__views__reports
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `engines/reports/app/views/reports`](views/reports.md) · Templates: files `1 .erb`. · uses 0, used by 1
