---
type: Part
title: "settings config"
description: "Settings: files `3 .rb, 1 .yml`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails app `.`](../@root.md) › settings `config`

# settings `config`

- Kind: settings
- Code: [`config/`](../../../../config/)

## What it does

- Files: `3 .rb, 1 .yml`

## Entry points and pages

None.

## Uses

- [folder `app`](app.md) · exact · 2 relations of parts inside · [`config/routes.rb:4`](../../../../config/routes.rb#L4)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__config["settings config"]:::this
  ruby_app___Aroot__app["folder app"]
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app["folder app"]:::outside
  subgraph ruby_app___Aroot__config ["settings config"]
    ruby_app___Aroot__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app___Aroot__config__routes_T2erb --> ruby_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `config/routes.rb`](config/routes~2erb.md) · Routes. · uses 1, used by 0
