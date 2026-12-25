---
type: Part
title: "Rails engine engines/reports"
description: "The monthly reports of the clinic."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails engine `engines/reports`

# Rails engine `engines/reports`

- Kind: Rails engine
- Output: library
- Code: [`engines/reports/reports.gemspec`](../../../engines/reports/reports.gemspec)
- Tags: `rails`

## What it does

The `description` in `reports.gemspec`: The monthly reports of the clinic.

## Entry points and pages

- REST `ANY /reports/*` · [`engines/reports/lib/reports/engine.rb:2`](../../../engines/reports/lib/reports/engine.rb#L2)
- REST `GET /summaries` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](engines-reports/app/controllers/reports/summaries_controller~2erb.md) · [`engines/reports/app/controllers/reports/summaries_controller.rb:4`](../../../engines/reports/app/controllers/reports/summaries_controller.rb#L4)
- Page `reports/summaries/index.html.erb` · [Ruby file `engines/reports/app/controllers/reports/summaries_controller.rb`](engines-reports/app/controllers/reports/summaries_controller~2erb.md) · [`engines/reports/app/views/reports/summaries/index.html.erb`](../../../engines/reports/app/views/reports/summaries/index.html.erb)

## Uses

None.

## Used by

- [Rails app `.`](@root.md) · exact · package dependency · [`Gemfile:6`](../../../Gemfile#L6)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  ruby_app__engines_reports("Rails engine engines/reports · library"):::this
  ruby_app___Aroot --> ruby_app__engines_reports
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app__engines_reports ["Rails engine engines/reports · library"]
    ruby_app__engines_reports__config["settings config"]
    ruby_app__engines_reports__app["folder app"]
    ruby_app__engines_reports__lib["folder lib"]
  end
  ruby_app__engines_reports__config --> ruby_app__engines_reports__app
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `engines/reports/config`](engines-reports/config.md) · Settings: files `1 .rb`. · uses 1, used by 0
- [folder `engines/reports/lib`](engines-reports/lib.md) · No description yet. · uses 0, used by 0

### Row 2

- [folder `engines/reports/app`](engines-reports/app.md) · No description yet. · uses 0, used by 1
