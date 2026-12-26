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
- calls of a website to a path that no part of the map serves
  - [`src/api/cart.ts:4`](../../src/api/cart.ts#L4)
- calls over the network with no fixed address or path in the code
- components that a template uses with no import line
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- scripts of component files in a language that the map cannot read
  - [`src/components/Legacy.vue:1`](../../src/components/Legacy.vue#L1)
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

7 of 15 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Vue component `src/components/Legacy.vue`](js-app/@root/src/components/+l+egacy~2evue.md) · [`src/components/Legacy.vue`](../../src/components/Legacy.vue)
- [Vue component `src/components/TopBar.vue`](js-app/@root/src/components/+t+op+b+ar~2evue.md) · [`src/components/TopBar.vue`](../../src/components/TopBar.vue)
- [Vue component `src/views/Home.vue`](js-app/@root/src/views/+h+ome~2evue.md) · [`src/views/Home.vue`](../../src/views/Home.vue)
- [folder `src`](js-app/@root/src.md) · [`src/App.vue`](../../src/App.vue)
- [folder `src/api`](js-app/@root/src/api.md) · [`src/api/cart.ts`](../../src/api/cart.ts)
- [folder `src/components`](js-app/@root/src/components.md) · [`src/components/Badge.vue`](../../src/components/Badge.vue)
- [folder `src/views`](js-app/@root/src/views.md) · [`src/views/Home.vue`](../../src/views/Home.vue)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Vite website shop-front")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Vite website `shop-front`](js-app/@root.md) · The start of the shop: it mounts the app with its router. · uses 0, used by 0
