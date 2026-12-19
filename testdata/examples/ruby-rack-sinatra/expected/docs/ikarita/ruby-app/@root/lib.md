---
type: Part
title: "folder lib"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Sinatra app `.`](../@root.md) › folder `lib`

# folder `lib`

- Kind: folder
- Code: [`lib/prices.rb`](../../../../lib/prices.rb)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Ruby file `app.rb`](app~2erb.md) · exact · 1 relation of a part inside · [`app.rb:2`](../../../../app.rb#L2)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app_T2erb["Ruby file app.rb"]
  ruby_app___Aroot__lib["folder lib"]:::this
  ruby_app___Aroot__app_T2erb --> ruby_app___Aroot__lib
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  ruby_app___Aroot__app_T2erb["Ruby file app.rb"]:::outside
  subgraph ruby_app___Aroot__lib ["folder lib"]
    ruby_app___Aroot__lib__prices_T2erb["Ruby file prices.rb"]
  end
  ruby_app___Aroot__app_T2erb --> ruby_app___Aroot__lib__prices_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `lib/prices.rb`](lib/prices~2erb.md) · The prices of each product. · uses 0, used by 1
