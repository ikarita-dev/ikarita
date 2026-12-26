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

- [website `page`](js-app/page.md) · [`page/wrangler.jsonc`](../../page/wrangler.jsonc)
- [Worker `workers/mail`](js-app/workers-mail.md) · [`workers/mail/wrangler.jsonc`](../../workers/mail/wrangler.jsonc)
- [JavaScript file `page/src/list.js`](js-app/page/src/list~2ejs.md) · [`page/src/list.js`](../../page/src/list.js)
- [JavaScript file `workers/mail/src/index.mjs`](js-app/workers-mail/src/index~2emjs.md) · [`workers/mail/src/index.mjs`](../../workers/mail/src/index.mjs)
- [folder `page/src`](js-app/page/src.md) · [`page/src/list.js`](../../page/src/list.js)
- [folder `workers/mail/src`](js-app/workers-mail/src.md) · [`workers/mail/src/index.mjs`](../../workers/mail/src/index.mjs)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  js_app__page("website page")
  js_app__workers_mail("Worker workers/mail")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [website `page`](js-app/page.md) · No description yet. · uses 0, used by 0
- [Worker `workers/mail`](js-app/workers-mail.md) · No description yet. · uses 0, used by 0
