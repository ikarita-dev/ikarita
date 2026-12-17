---
type: Part
title: "library web"
description: "Each form of a variable in JavaScript."
x-ikarita-format: "1"
---

[Map](../README.md) › library `web`

# library `web`

- Kind: library
- Code: [`web/package.json`](../../../web/package.json)

## What it does

The `description` in `package.json`: Each form of a variable in JavaScript.

The doc comment:

> Loads each file of the forms.

## Entry points and pages

None.

## Uses

- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `stripe`, and 1 relation of a part inside · [`web/package.json:5`](../../../web/package.json#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  js_app__web("library web"):::this
  outside_service__service_stripe[/"payment service Stripe"/]
  js_app__web --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph js_app__web ["library web"]
    js_app__web__src["folder src"]
  end
  js_app__web__src --> outside_service__service_stripe
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `web/src`](web/src.md) · Loads each file of the forms. · uses 1, used by 0
