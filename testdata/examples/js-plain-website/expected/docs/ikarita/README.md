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
  - [`one.js`](../../one.js)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

6 of 6 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [website `site`](js-app/site.md) · [`site/index.html`](../../site/index.html)
- [JavaScript file `site/js/menu.js`](js-app/site/js/menu~2ejs.md) · [`site/js/menu.js`](../../site/js/menu.js)
- [JavaScript file `site/js/open.js`](js-app/site/js/open~2ejs.md) · [`site/js/open.js`](../../site/js/open.js)
- [JavaScript file `site/scripts/theme.js`](js-app/site/scripts/theme~2ejs.md) · [`site/scripts/theme.js`](../../site/scripts/theme.js)
- [folder `site/js`](js-app/site/js.md) · [`site/js/menu.js`](../../site/js/menu.js)
- [folder `site/scripts`](js-app/site/scripts.md) · [`site/scripts/theme.js`](../../site/scripts/theme.js)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app__site("website site")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [website `site`](js-app/site.md) · No description yet. · uses 0, used by 0
