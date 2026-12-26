---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## The path of a request

In [Next.js app `apps/web`](js-app/apps-web.md):

- The way in: [folder `apps/web/app`](js-app/apps-web/app.md) · URLs: 1
- The code that answers: [folder `apps/web/app`](js-app/apps-web/app.md)
- The pages: [folder `apps/web/app`](js-app/apps-web/app.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

- JavaScript and TypeScript files outside a package and a website
  - [`packages/testkit/index.js`](../../packages/testkit/index.js)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

8 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Next.js app `apps/web`](js-app/apps-web.md) · [`apps/web/package.json`](../../apps/web/package.json)
- [library `packages/money`](js-app/packages-money.md) · [`packages/money/package.json`](../../packages/money/package.json)
- [Node.js program `tools/report`](js-app/tools-report.md) · [`tools/report/package.json`](../../tools/report/package.json)
- [TypeScript file `apps/web/app/page.tsx`](js-app/apps-web/app/page~2etsx.md) · [`apps/web/app/page.tsx`](../../apps/web/app/page.tsx)
- [TypeScript file `packages/money/src/index.ts`](js-app/packages-money/src/index~2ets.md) · [`packages/money/src/index.ts`](../../packages/money/src/index.ts)
- [TypeScript file `packages/money/src/types.ts`](js-app/packages-money/src/types~2ets.md) · [`packages/money/src/types.ts`](../../packages/money/src/types.ts)
- [JavaScript file `tools/report/main.mjs`](js-app/tools-report/main~2emjs.md) · [`tools/report/main.mjs`](../../tools/report/main.mjs)
- [folder `packages/money/src`](js-app/packages-money/src.md) · [`packages/money/src/index.ts`](../../packages/money/src/index.ts)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  js_app__apps_web("Next.js app apps/web · website")
  js_app__packages_money("library packages/money")
  js_app__tools_report("Node.js program tools/report")
  js_app__apps_web --> js_app__packages_money
  js_app__tools_report --> js_app__packages_money
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Next.js app `apps/web`](js-app/apps-web.md) · website · No description yet. · uses 1, used by 0
- [Node.js program `tools/report`](js-app/tools-report.md) · No description yet. · uses 1, used by 0

### Row 2

- [library `packages/money`](js-app/packages-money.md) · No description yet. · uses 0, used by 2
