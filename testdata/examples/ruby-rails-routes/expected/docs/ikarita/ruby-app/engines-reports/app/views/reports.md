---
type: Part
title: "templates engines/reports/app/views/reports"
description: "Templates: files `1 .erb`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails engine `engines/reports`](../../../engines-reports.md) › [folder `engines/reports/app`](../../app.md) › [templates `engines/reports/app/views`](../views.md) › templates `engines/reports/app/views/reports`

# templates `engines/reports/app/views/reports`

- Kind: templates
- Code: [`engines/reports/app/views/reports/`](../../../../../../engines/reports/app/views/reports/)

## What it does

- Files: `1 .erb`
- Folders: `summaries`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Rails controllers `engines/reports/app/controllers`](../controllers.md) · exact · 1 relation of a part inside · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__app__controllers["Rails controllers controllers"]:::outside
  ruby_app__engines_reports__app__views__reports["templates reports"]:::this
  ruby_app__engines_reports__app__controllers --> ruby_app__engines_reports__app__views__reports
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__engines_reports__app__controllers["Rails controllers controllers"]:::outside
  subgraph ruby_app__engines_reports__app__views__reports ["templates reports"]
    ruby_app__engines_reports__app__views__reports__summaries["templates summaries"]
  end
  ruby_app__engines_reports__app__controllers --> ruby_app__engines_reports__app__views__reports__summaries
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [templates `engines/reports/app/views/reports/summaries`](reports/summaries.md) · Templates: files `1 .erb`. · uses 0, used by 1
