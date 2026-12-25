---
type: Part
title: "view helpers app/helpers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › view helpers `app/helpers`

# view helpers `app/helpers`

- Kind: view helpers
- Code: [`app/helpers/cards_helper.rb`](../../../../../app/helpers/cards_helper.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [error tracking `Sentry`](../../../outside-service/service-sentry.md) · exact · 1 relation of a part inside · [`app/helpers/cards_helper.rb:7`](../../../../../app/helpers/cards_helper.rb#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__helpers["view helpers helpers"]:::this
  outside_service__service_sentry[/"error tracking Sentry"/]:::outside
  ruby_app___Aroot__app__helpers --> outside_service__service_sentry
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_sentry[/"error tracking Sentry"/]:::outside
  subgraph ruby_app___Aroot__app__helpers ["view helpers helpers"]
    ruby_app___Aroot__app__helpers__cards_Uhelper_T2erb["Ruby file cards_helper.rb"]
  end
  ruby_app___Aroot__app__helpers__cards_Uhelper_T2erb --> outside_service__service_sentry
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/helpers/cards_helper.rb`](helpers/cards_helper~2erb.md) · Draws a card around a note. · uses 1, used by 0
