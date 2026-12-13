---
type: Part
title: "Go module tools/feed"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/feed`

# Go module `tools/feed`

- Kind: Go module
- Code: [`tools/feed/go.mod`](../../../tools/feed/go.mod)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Go module `example.com/market`](@root.md) · exact · 1 relation of a part inside · [`market.go:7`](../../../market.go#L7)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/market"}}
  go_module__tools_feed{{"Go module tools/feed"}}:::this
  go_module___Aroot --> go_module__tools_feed
  classDef this stroke-width:3px
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/market"}}:::outside
  subgraph go_module__tools_feed ["Go module tools/feed"]
    go_module__tools_feed__prices[["Go package prices · library"]]
  end
  go_module___Aroot --> go_module__tools_feed__prices
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/feed/prices`](tools-feed/prices.md) · library · Package prices gives the last prices of the feed. · uses 0, used by 1
