---
type: Part
title: "Sinatra app ."
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Sinatra app `.`

# Sinatra app `.`

- Kind: Sinatra app
- Output: website
- Code: [`config.ru`](../../../config.ru)
- Tags: `sinatra`

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 4 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot ["Sinatra app . · website"]
    ruby_app___Aroot__app_T2erb["Ruby file app.rb"]
    ruby_app___Aroot__broken_T2erb["Ruby file broken.rb"]
    ruby_app___Aroot__latin_T2erb["Ruby file latin.rb"]
    ruby_app___Aroot__prices_T2erb["Ruby file prices.rb"]
  end
  ruby_app___Aroot__app_T2erb -.-> ruby_app___Aroot__prices_T2erb
  ruby_app___Aroot__broken_T2erb -.-> ruby_app___Aroot__prices_T2erb
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app.rb`](@root/app~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `broken.rb`](@root/broken~2erb.md) · No description in the code. · uses 1, used by 0
- [Ruby file `latin.rb`](@root/latin~2erb.md) · No description in the code. · uses 0, used by 0

### Row 2

- [Ruby file `prices.rb`](@root/prices~2erb.md) · The prices. · uses 0, used by 2
