---
type: Part
title: "settings apps/help/config"
description: "Settings: files `1 .rb`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `apps/help`](../apps-help.md) › settings `apps/help/config`

# settings `apps/help/config`

- Kind: settings
- Code: [`apps/help/config/`](../../../../apps/help/config/)

## What it does

- Files: `1 .rb`

## Entry points and pages

None.

## Uses

- [folder `apps/help/app`](app.md) · exact · 1 relation of a part inside · [`apps/help/config/routes.rb:2`](../../../../apps/help/config/routes.rb#L2)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__apps_help__config["settings config"]:::this
  ruby_app__apps_help__app["folder app"]
  ruby_app__apps_help__config --> ruby_app__apps_help__app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__apps_help__app["folder app"]:::outside
  subgraph ruby_app__apps_help__config ["settings config"]
    ruby_app__apps_help__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app__apps_help__config__routes_T2erb --> ruby_app__apps_help__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `apps/help/config/routes.rb`](config/routes~2erb.md) · Routes. · uses 1, used by 0
