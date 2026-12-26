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

In [Next.js app `school-web`](js-app/@root.md):

- The way in: [folder `app`](js-app/@root/app.md) · URLs: 4
- The code that answers: [folder `app`](js-app/@root/app.md)
- The pages: [folder `app`](js-app/@root/app.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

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

5 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `app/api`](js-app/@root/app/api.md) · [`app/api/search/route.ts`](../../app/api/search/route.ts)
- [folder `app/api/search`](js-app/@root/app/api/search.md) · [`app/api/search/route.ts`](../../app/api/search/route.ts)
- [folder `app/learn`](js-app/@root/app/learn.md) · [`app/learn/[slug]/page.tsx`](../../app/learn/%5Bslug%5D/page.tsx)
- [folder `app/learn/[slug]`](js-app/@root/app/learn/~5bslug~5d.md) · [`app/learn/[slug]/page.tsx`](../../app/learn/%5Bslug%5D/page.tsx)
- [folder `lib`](js-app/@root/lib.md) · [`lib/content.ts`](../../lib/content.ts)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  js_app___Aroot("Next.js app school-web · website")
  js_app___Aroot -.-> data_store__content_folder_content
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Next.js app `school-web`](js-app/@root.md) · website · The website of the school. · uses 1, used by 0

### Row 2

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `3 .mdx, 1 .md`. · uses 0, used by 1
