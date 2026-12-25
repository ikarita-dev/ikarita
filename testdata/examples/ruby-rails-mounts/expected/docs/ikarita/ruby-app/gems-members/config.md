---
type: Part
title: "settings gems/members/config"
description: "Settings: files `1 .rb`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Rails engine `gems/members`](../gems-members.md) › settings `gems/members/config`

# settings `gems/members/config`

- Kind: settings
- Code: [`gems/members/config/`](../../../../gems/members/config/)

## What it does

- Files: `1 .rb`

## Entry points and pages

None.

## Uses

- [folder `gems/members/app`](app.md) · exact · 1 relation of a part inside · [`gems/members/config/routes.rb:2`](../../../../gems/members/config/routes.rb#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app__gems_members__config["settings config"]:::this
  ruby_app__gems_members__app["folder app"]
  ruby_app__gems_members__config --> ruby_app__gems_members__app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app__gems_members__app["folder app"]:::outside
  subgraph ruby_app__gems_members__config ["settings config"]
    ruby_app__gems_members__config__routes_T2erb["routes routes.rb"]
  end
  ruby_app__gems_members__config__routes_T2erb --> ruby_app__gems_members__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `gems/members/config/routes.rb`](config/routes~2erb.md) · Routes. · uses 1, used by 0
