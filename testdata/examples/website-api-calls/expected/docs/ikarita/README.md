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
  - [`lonely/src/main.ts:1`](../../lonely/src/main.ts#L1)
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

14 of 18 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [TypeScript file `combo/src/app.ts`](js-app/combo/src/app~2ets.md) · [`combo/src/app.ts`](../../combo/src/app.ts)
- [TypeScript file `combo/worker/index.ts`](js-app/combo/worker/index~2ets.md) · [`combo/worker/index.ts`](../../combo/worker/index.ts)
- [TypeScript file `lonely/src/main.ts`](js-app/lonely/src/main~2ets.md) · [`lonely/src/main.ts`](../../lonely/src/main.ts)
- [TypeScript file `web/src/admin.ts`](js-app/web/src/admin~2ets.md) · [`web/src/admin.ts`](../../web/src/admin.ts)
- [TypeScript file `web/src/cdn.ts`](js-app/web/src/cdn~2ets.md) · [`web/src/cdn.ts`](../../web/src/cdn.ts)
- [TypeScript file `web/src/forecast.ts`](js-app/web/src/forecast~2ets.md) · [`web/src/forecast.ts`](../../web/src/forecast.ts)
- [TypeScript file `web/src/list.ts`](js-app/web/src/list~2ets.md) · [`web/src/list.ts`](../../web/src/list.ts)
- [TypeScript file `web/src/main.ts`](js-app/web/src/main~2ets.md) · [`web/src/main.ts`](../../web/src/main.ts)
- [TypeScript file `worker/src/index.ts`](js-app/worker/src/index~2ets.md) · [`worker/src/index.ts`](../../worker/src/index.ts)
- [folder `combo/src`](js-app/combo/src.md) · [`combo/src/app.ts`](../../combo/src/app.ts)
- [folder `combo/worker`](js-app/combo/worker.md) · [`combo/worker/index.ts`](../../combo/worker/index.ts)
- [folder `lonely/src`](js-app/lonely/src.md) · [`lonely/src/main.ts`](../../lonely/src/main.ts)
- [folder `web/src`](js-app/web/src.md) · [`web/src/admin.ts`](../../web/src/admin.ts)
- [folder `worker/src`](js-app/worker/src.md) · [`worker/src/index.ts`](../../worker/src/index.ts)

## The top of the repository

The top of the repository has 4 parts and 2 relations.

```mermaid
flowchart TB
  js_app__combo("Worker combo · website")
  js_app__lonely("Vite website lonely")
  js_app__web("Vite website web")
  js_app__worker("Worker worker")
  js_app__web -.-> js_app__worker
  js_app__worker --> js_app__web
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Worker `combo`](js-app/combo.md) · website · A website and its Worker in one package. · uses 0, used by 0
- [Vite website `lonely`](js-app/lonely.md) · A website whose API is deployed on its own. · uses 0, used by 0
- [Vite website `web`](js-app/web.md) · The shop website. · uses 1, used by 1

### Row 2

- [Worker `worker`](js-app/worker.md) · The API of the shop, on a Worker. · uses 1, used by 1
