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

10 of 12 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Nuxt app `people`](js-app/@root.md) · [`package.json`](../../package.json)
- [Vue component `components/UserCard.vue`](js-app/@root/components/+u+ser+c+ard~2evue.md) · [`components/UserCard.vue`](../../components/UserCard.vue)
- [Vue component `layouts/default.vue`](js-app/@root/layouts/default~2evue.md) · [`layouts/default.vue`](../../layouts/default.vue)
- [Vue component `pages/-draft.vue`](js-app/@root/pages/~2ddraft~2evue.md) · [`pages/-draft.vue`](../../pages/-draft.vue)
- [Vue component `pages/users/_id.vue`](js-app/@root/pages/users/_id~2evue.md) · [`pages/users/_id.vue`](../../pages/users/_id.vue)
- [Vue component `pages/users/index.vue`](js-app/@root/pages/users/index~2evue.md) · [`pages/users/index.vue`](../../pages/users/index.vue)
- [folder `components`](js-app/@root/components.md) · [`components/UserCard.vue`](../../components/UserCard.vue)
- [folder `layouts`](js-app/@root/layouts.md) · [`layouts/default.vue`](../../layouts/default.vue)
- [folder `pages`](js-app/@root/pages.md) · [`pages/-draft.vue`](../../pages/-draft.vue)
- [folder `pages/users`](js-app/@root/pages/users.md) · [`pages/users/_id.vue`](../../pages/users/_id.vue)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  js_app___Aroot("Nuxt app people · website")
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Nuxt app `people`](js-app/@root.md) · website · No description yet. · uses 0, used by 0
