---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- components and functions that the framework imports with no import line
  - [`package.json`](../../package.json)
- components that a template uses with no import line
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

12 of 14 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Nuxt app `orders`](js-app/@root.md) · [`package.json`](../../package.json)
- [Vue component `app/app.vue`](js-app/@root/app/app~2evue.md) · [`app/app.vue`](../../app/app.vue)
- [Vue component `app/components/OrderLines.vue`](js-app/@root/app/components/+o+rder+l+ines~2evue.md) · [`app/components/OrderLines.vue`](../../app/components/OrderLines.vue)
- [Vue component `app/pages/(admin)/settings.vue`](js-app/@root/app/pages/~28admin~29/settings~2evue.md) · [`app/pages/(admin)/settings.vue`](../../app/pages/%28admin%29/settings.vue)
- [Vue component `app/pages/[...slug].vue`](js-app/@root/app/pages/~5b~2e~2e~2eslug~5d~2evue.md) · [`app/pages/[...slug].vue`](../../app/pages/%5B...slug%5D.vue)
- [Vue component `app/pages/index.vue`](js-app/@root/app/pages/index~2evue.md) · [`app/pages/index.vue`](../../app/pages/index.vue)
- [folder `app`](js-app/@root/app.md) · [`app/app.vue`](../../app/app.vue)
- [folder `app/components`](js-app/@root/app/components.md) · [`app/components/OrderLines.vue`](../../app/components/OrderLines.vue)
- [folder `app/composables`](js-app/@root/app/composables.md) · [`app/composables/useCart.ts`](../../app/composables/useCart.ts)
- [folder `app/pages`](js-app/@root/app/pages.md) · [`app/pages/(admin)/settings.vue`](../../app/pages/%28admin%29/settings.vue)
- [folder `app/pages/(admin)`](js-app/@root/app/pages/~28admin~29.md) · [`app/pages/(admin)/settings.vue`](../../app/pages/%28admin%29/settings.vue)
- [folder `app/pages/orders`](js-app/@root/app/pages/orders.md) · [`app/pages/orders/[id].vue`](../../app/pages/orders/%5Bid%5D.vue)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Nuxt app orders · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Nuxt app `orders`](js-app/@root.md) · website · No description yet. · uses 0, used by 0
