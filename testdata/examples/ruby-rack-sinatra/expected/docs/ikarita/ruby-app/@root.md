---
type: Part
title: "Sinatra app ."
description: "The public API of the price list."
x-ikarita-format: "1"
---

[Map](../README.md) › Sinatra app `.`

# Sinatra app `.`

- Kind: Sinatra app
- Output: website
- Code: [`config.ru`](../../../config.ru)
- Tags: `sinatra`

## What it does

> The public API of the price list.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph ruby_app___Aroot ["Sinatra app . · website"]
    ruby_app___Aroot__app_T2erb["Ruby file app.rb"]
    ruby_app___Aroot__lib["folder lib"]
  end
  ruby_app___Aroot__app_T2erb --> ruby_app___Aroot__lib
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app.rb`](@root/app~2erb.md) · The routes of the price list. · uses 1, used by 0

### Row 2

- [folder `lib`](@root/lib.md) · No description in the code. · uses 0, used by 1
