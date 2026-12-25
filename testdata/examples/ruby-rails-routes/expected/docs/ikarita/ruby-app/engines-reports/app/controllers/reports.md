---
type: Part
title: "folder engines/reports/app/controllers/reports"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails engine `engines/reports`](../../../engines-reports.md) › [folder `engines/reports/app`](../../app.md) › [Rails controllers `engines/reports/app/controllers`](../controllers.md) › folder `engines/reports/app/controllers/reports`

# folder `engines/reports/app/controllers/reports`

- Kind: folder
- Code: [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /summaries` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](reports/summaries_controller~2erb.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)
- Page `reports/summaries/index.html.erb` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](reports/summaries_controller~2erb.md) · [`engines/reports/app/views/reports/summaries/index.html.erb`](../../../../../../engines/reports/app/views/reports/summaries/index.html.erb)

## Uses

- [templates `engines/reports/app/views`](../views.md) · exact · 1 relation of a part inside · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)

## Used by

- [settings `engines/reports/config`](../../config.md) · exact · 1 relation of a part inside · [`engines/reports/config/routes.rb:2`](../../../../../../engines/reports/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__config["settings config"]:::outside
  ruby_app__engines_reports__app__controllers__reports["folder reports"]:::this
  ruby_app__engines_reports__app__views["templates views"]:::outside
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app__controllers__reports
  ruby_app__engines_reports__app__controllers__reports --> ruby_app__engines_reports__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__engines_reports__config["settings config"]:::outside
  ruby_app__engines_reports__app__views["templates views"]:::outside
  subgraph ruby_app__engines_reports__app__controllers__reports ["folder reports"]
    ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb["Ruby file summaries_controller.rb"]
  end
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb
  ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb --> ruby_app__engines_reports__app__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](reports/summaries_controller~2erb.md) · Shows the summary of each month. · uses 1, used by 1
