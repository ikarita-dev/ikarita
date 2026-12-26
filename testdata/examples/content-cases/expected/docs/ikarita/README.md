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

In [Next.js app `apps/guide`](js-app/apps-guide.md):

- The way in: [folder `apps/guide/app`](js-app/apps-guide/app.md) · URLs: 1
- The code that answers: [folder `apps/guide/app`](js-app/apps-guide/app.md)
- The pages: [folder `apps/guide/app`](js-app/apps-guide/app.md)

In [Next.js app `apps/lessons`](js-app/apps-lessons.md):

- The way in: [folder `apps/lessons/app`](js-app/apps-lessons/app.md) · URLs: 1
- The code that answers: [folder `apps/lessons/app`](js-app/apps-lessons/app.md)
- The pages: [folder `apps/lessons/app`](js-app/apps-lessons/app.md)

In [Next.js app `apps/menu`](js-app/apps-menu.md):

- The way in: [folder `apps/menu/app`](js-app/apps-menu/app.md) · URLs: 1
- The code that answers: [folder `apps/menu/app`](js-app/apps-menu/app.md)
- The pages: [folder `apps/menu/app`](js-app/apps-menu/app.md)

In [Next.js app `apps/pages`](js-app/apps-pages.md):

- The way in: [folder `apps/pages/app`](js-app/apps-pages/app.md) · URLs: 7
- The code that answers: [folder `apps/pages/app`](js-app/apps-pages/app.md)
- The pages: [folder `apps/pages/app`](js-app/apps-pages/app.md)

In [Next.js app `apps/paths`](js-app/apps-paths.md):

- The way in: [folder `apps/paths/app`](js-app/apps-paths/app.md) · URLs: 1
- The code that answers: [folder `apps/paths/app`](js-app/apps-paths/app.md)
- The pages: [folder `apps/paths/app`](js-app/apps-paths/app.md)

In [Next.js app `apps/shop`](js-app/apps-shop.md):

- The way in: [folder `apps/shop/app`](js-app/apps-shop/app.md) · URLs: 1
- The code that answers: [folder `apps/shop/app`](js-app/apps-shop/app.md)
- The pages: [folder `apps/shop/app`](js-app/apps-shop/app.md)

In [Next.js app `apps/walk`](js-app/apps-walk.md):

- The way in: [folder `apps/walk/app`](js-app/apps-walk/app.md) · URLs: 1
- The code that answers: [folder `apps/walk/app`](js-app/apps-walk/app.md)
- The pages: [folder `apps/walk/app`](js-app/apps-walk/app.md)

In [Next.js app `apps/web`](js-app/apps-web.md):

- The way in: [folder `apps/web/app`](js-app/apps-web/app.md) · URLs: 1
- The code that answers: [folder `apps/web/app`](js-app/apps-web/app.md)
- The pages: [folder `apps/web/app`](js-app/apps-web/app.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- content folders that the code names by a path that is not a fixed text
  - [`apps/paths/src/terms.ts:8`](../../apps/paths/src/terms.ts#L8)
- entry points of frameworks with no pattern
- files that JavaScript loads with new URL or import.meta.glob
  - [`apps/paths/src/prices.ts:3`](../../apps/paths/src/prices.ts#L3)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

18 of 55 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `apps/menu/public/js/menu.js`](js-app/apps-menu/public/js/menu~2ejs.md) · [`apps/menu/public/js/menu.js`](../../apps/menu/public/js/menu.js)
- [folder `apps/guide/app/docs`](js-app/apps-guide/app/docs.md) · [`apps/guide/app/docs/page.tsx`](../../apps/guide/app/docs/page.tsx)
- [folder `apps/lessons/app/learn`](js-app/apps-lessons/app/learn.md) · [`apps/lessons/app/learn/page.tsx`](../../apps/lessons/app/learn/page.tsx)
- [folder `apps/lessons/lib`](js-app/apps-lessons/lib.md) · [`apps/lessons/lib/content.ts`](../../apps/lessons/lib/content.ts)
- [folder `apps/menu/public/js`](js-app/apps-menu/public/js.md) · [`apps/menu/public/js/menu.js`](../../apps/menu/public/js/menu.js)
- [folder `apps/pages/app/a`](js-app/apps-pages/app/a.md) · [`apps/pages/app/a/page.tsx`](../../apps/pages/app/a/page.tsx)
- [folder `apps/pages/app/b`](js-app/apps-pages/app/b.md) · [`apps/pages/app/b/page.tsx`](../../apps/pages/app/b/page.tsx)
- [folder `apps/pages/app/c`](js-app/apps-pages/app/c.md) · [`apps/pages/app/c/page.tsx`](../../apps/pages/app/c/page.tsx)
- [folder `apps/pages/app/d`](js-app/apps-pages/app/d.md) · [`apps/pages/app/d/page.tsx`](../../apps/pages/app/d/page.tsx)
- [folder `apps/pages/app/e`](js-app/apps-pages/app/e.md) · [`apps/pages/app/e/page.tsx`](../../apps/pages/app/e/page.tsx)
- [folder `apps/pages/app/f`](js-app/apps-pages/app/f.md) · [`apps/pages/app/f/page.tsx`](../../apps/pages/app/f/page.tsx)
- [folder `apps/pages/app/g`](js-app/apps-pages/app/g.md) · [`apps/pages/app/g/page.tsx`](../../apps/pages/app/g/page.tsx)
- [folder `apps/pages/lib`](js-app/apps-pages/lib.md) · [`apps/pages/lib/posts.ts`](../../apps/pages/lib/posts.ts)
- [folder `apps/paths/src`](js-app/apps-paths/src.md) · [`apps/paths/src/prices.ts`](../../apps/paths/src/prices.ts)
- [folder `apps/shop/lib`](js-app/apps-shop/lib.md) · [`apps/shop/lib/prices.ts`](../../apps/shop/lib/prices.ts)
- [folder `apps/walk/app/far`](js-app/apps-walk/app/far.md) · [`apps/walk/app/far/page.tsx`](../../apps/walk/app/far/page.tsx)
- [folder `apps/walk/lib`](js-app/apps-walk/lib.md) · [`apps/walk/lib/a.ts`](../../apps/walk/lib/a.ts)
- [folder `apps/web/lib`](js-app/apps-web/lib.md) · [`apps/web/lib/prices.ts`](../../apps/web/lib/prices.ts)

## The top of the repository

The top of the repository has 15 parts and 7 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Next.js app `apps/guide`](js-app/apps-guide.md) · website · The website guide. · uses 1, used by 0
- [Next.js app `apps/lessons`](js-app/apps-lessons.md) · website · The website lessons. · uses 1, used by 0
- [Next.js app `apps/menu`](js-app/apps-menu.md) · website · The website menu. · uses 0, used by 0
- [Next.js app `apps/pages`](js-app/apps-pages.md) · website · The website pages. · uses 1, used by 0
- [Next.js app `apps/paths`](js-app/apps-paths.md) · website · The website paths. · uses 1, used by 0
- [command-line program `apps/tool`](js-app/apps-tool.md) · Prints the words. · uses 1, used by 0

### Row 2

- [Next.js app `apps/walk`](js-app/apps-walk.md) · website · The website walk. · uses 1, used by 0
- [Next.js app `apps/web`](js-app/apps-web.md) · website · The website web. · uses 1, used by 0

### Row 3

- [Next.js app `apps/shop`](js-app/apps-shop.md) · website · The website shop. · uses 0, used by 1

### Row 4

- [content folder `apps/guide/docs`](data-store/content-folder-apps~2fguide~2fdocs.md) · Content folder: files `1 .md`. · uses 0, used by 1
- [content folder `apps/lessons/content`](data-store/content-folder-apps~2flessons~2fcontent.md) · Content folder: files `10 .mdx`. · uses 0, used by 1
- [content folder `apps/pages/posts`](data-store/content-folder-apps~2fpages~2fposts.md) · Content folder: files `1 .md`. · uses 0, used by 1
- [content folder `apps/paths/data`](data-store/content-folder-apps~2fpaths~2fdata.md) · Content folder: files `2 .json`. · uses 0, used by 1
- [content folder `apps/tool/words`](data-store/content-folder-apps~2ftool~2fwords.md) · Content folder: files `1 .txt`. · uses 0, used by 1
- [content folder `apps/walk/notes`](data-store/content-folder-apps~2fwalk~2fnotes.md) · Content folder: files `1 .md`. · uses 0, used by 1
