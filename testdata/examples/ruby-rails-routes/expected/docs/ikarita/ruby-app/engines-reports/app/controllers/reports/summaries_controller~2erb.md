---
type: Part
title: "Ruby file engines/reports/app/controllers/reports/summaries_controller.rb"
description: "Shows the summary of each month."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [Rails engine `engines/reports`](../../../../engines-reports.md) › [folder `engines/reports/app`](../../../app.md) › [Rails controllers `engines/reports/app/controllers`](../../controllers.md) › [folder `engines/reports/app/controllers/reports`](../reports.md) › Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`

# Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`

- Kind: Ruby file
- Code: [`engines/reports/app/controllers/reports/summaries_controller.rb`](../../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb)

## What it does

> Shows the summary of each month.

## Entry points and pages

- REST `GET /summaries` · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)
- Page `reports/summaries/index.html.erb` · [`engines/reports/app/views/reports/summaries/index.html.erb`](../../../../../../../engines/reports/app/views/reports/summaries/index.html.erb)

## Uses

- [templates `engines/reports/app/views`](../../views.md) · exact · 1 relation of a part inside · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../../../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)

## Used by

- [settings `engines/reports/config`](../../../config.md) · exact · 1 relation of a part inside · [`engines/reports/config/routes.rb:2`](../../../../../../../engines/reports/config/routes.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app__engines_reports__config["settings config"]:::outside
  ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb["Ruby file summaries_controller.rb"]:::this
  ruby_app__engines_reports__app__views["templates views"]:::outside
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb
  ruby_app__engines_reports__app__controllers__reports__summaries_Ucontroller_T2erb --> ruby_app__engines_reports__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
