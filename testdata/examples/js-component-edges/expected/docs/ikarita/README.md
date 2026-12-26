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

- JavaScript and TypeScript files that the map reads only in part
  - [`src/Open.vue`](../../src/Open.vue)
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- components that a template uses with no import line
- entry points of frameworks with no pattern
- files too large or too deeply nested to read
  - [`src/Latin.vue`](../../src/Latin.vue)
- imports of a file that the map leaves out
  - [`src/main.js:8`](../../src/main.js#L8)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

9 of 24 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Vue app `laravel`](js-app/laravel.md) · [`laravel/package.json`](../../laravel/package.json)
- [Vue component `src/Cart.vue`](js-app/@root/src/+c+art~2evue.md) · [`src/Cart.vue`](../../src/Cart.vue)
- [Vue component `src/Latin.vue`](js-app/@root/src/+l+atin~2evue.md) · [`src/Latin.vue`](../../src/Latin.vue)
- [folder `cli/src`](js-app/cli/src.md) · [`cli/src/App.vue`](../../cli/src/App.vue)
- [folder `cli/src/components`](js-app/cli/src/components.md) · [`cli/src/components/Hello.vue`](../../cli/src/components/Hello.vue)
- [folder `laravel/resources`](js-app/laravel/resources.md) · [`laravel/resources/js/Layouts/Main.vue`](../../laravel/resources/js/Layouts/Main.vue)
- [folder `laravel/resources/js`](js-app/laravel/resources/js.md) · [`laravel/resources/js/Layouts/Main.vue`](../../laravel/resources/js/Layouts/Main.vue)
- [folder `laravel/resources/js/Layouts`](js-app/laravel/resources/js/+l+ayouts.md) · [`laravel/resources/js/Layouts/Main.vue`](../../laravel/resources/js/Layouts/Main.vue)
- [folder `src`](js-app/@root/src.md) · [`src/Bom.svelte`](../../src/Bom.svelte)

## The top of the repository

The top of the repository has 3 parts and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Vue app edges · website")
  js_app__cli("Vue app cli · website")
  js_app__laravel("Vue app laravel · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Vue app `edges`](js-app/@root.md) · website · The start of the odd files: it loads each one. · uses 0, used by 0
- [Vue app `cli`](js-app/cli.md) · website · The start of the Vue CLI app. · uses 0, used by 0
- [Vue app `laravel`](js-app/laravel.md) · website · No description yet. · uses 0, used by 0
