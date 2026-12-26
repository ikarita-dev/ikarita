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

- JavaScript and TypeScript files outside a package and a website
  - [`packages/bad/index.js`](../../packages/bad/index.js)
  - [`templates/new/index.js`](../../templates/new/index.js)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- configuration files of JavaScript that cannot be read
  - [`packages/bad/package.json`](../../packages/bad/package.json)
  - [`packages/deep/package.json`](../../packages/deep/package.json)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

2 of 2 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [library `good`](js-app/good.md) · [`good/package.json`](../../good/package.json)
- [TypeScript file `good/a.ts`](js-app/good/a~2ets.md) · [`good/a.ts`](../../good/a.ts)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app__good("library good")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [library `good`](js-app/good.md) · No description yet. · uses 0, used by 0
