---
type: Part
title: "folder engines/reports/app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails engine `engines/reports`](../engines-reports.md) › folder `engines/reports/app`

# folder `engines/reports/app`

- Kind: folder
- Code: [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../../../engines/reports/app/controllers/reports/summaries_controller.rb)

## What it does

No description yet.

## Entry points and pages

- REST `GET /summaries` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](app/controllers/reports/summaries_controller~2erb.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)
- Page `reports/summaries/index.html.erb` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](app/controllers/reports/summaries_controller~2erb.md) · [`engines/reports/app/views/reports/summaries/index.html.erb`](../../../../engines/reports/app/views/reports/summaries/index.html.erb)

## Uses

None.

## Used by

- [settings `engines/reports/config`](config.md) · exact · 1 relation of a part inside · [`engines/reports/config/routes.rb:2`](../../../../engines/reports/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__config["settings config"]
  ruby_app__engines_reports__app["folder app"]:::this
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  ruby_app__engines_reports__config["settings config"]:::outside
  subgraph ruby_app__engines_reports__app ["folder app"]
    ruby_app__engines_reports__app__controllers["Rails controllers controllers"]
    ruby_app__engines_reports__app__views["templates views"]
  end
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app__controllers
  ruby_app__engines_reports__app__controllers --> ruby_app__engines_reports__app__views
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Rails controllers `engines/reports/app/controllers`](app/controllers.md) · No description yet. · uses 1, used by 1

### Row 2

- [templates `engines/reports/app/views`](app/views.md) · Templates: files `1 .erb`. · uses 0, used by 1
