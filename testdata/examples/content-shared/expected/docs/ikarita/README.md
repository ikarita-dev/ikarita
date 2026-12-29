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

In [Rails app `apps/help`](ruby-app/apps-help.md):

- The way in: [routes `apps/help/config/routes.rb`](ruby-app/apps-help/config/routes~2erb.md) · URLs: 1
- The code that answers: [Rails controllers `apps/help/app/controllers`](ruby-app/apps-help/app/controllers.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls to a route of a Next.js app with a variable in place of a fixed word, or with an address from a property, an object or a function
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tables of a Next.js app that do not come from Prisma or Drizzle
- tests, examples, benchmarks and build scripts
- the path of a request, and the tables of a database, outside the Rails app and the Next.js app
- which code of a Rails app reads a table, and which code writes it

## Descriptions

5 of 11 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [JavaScript file `packages/lessons/index.js`](js-app/packages-lessons/index~2ejs.md) · [`packages/lessons/index.js`](../../packages/lessons/index.js)
- [folder `apps/web/app/learn`](js-app/apps-web/app/learn.md) · [`apps/web/app/learn/page.tsx`](../../apps/web/app/learn/page.tsx)
- [folder `apps/help/app`](ruby-app/apps-help/app.md) · [`apps/help/app/controllers/faqs_controller.rb`](../../apps/help/app/controllers/faqs_controller.rb)
- [Rails controllers `apps/help/app/controllers`](ruby-app/apps-help/app/controllers.md) · [`apps/help/app/controllers/faqs_controller.rb`](../../apps/help/app/controllers/faqs_controller.rb)
- [Rails models `apps/help/app/models`](ruby-app/apps-help/app/models.md) · [`apps/help/app/models/faq.rb`](../../apps/help/app/models/faq.rb)

## The top of the repository

The top of the repository has 4 parts and 3 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  js_app__apps_web("Next.js app apps/web · website")
  js_app__packages_lessons("library packages/lessons")
  ruby_app__apps_help("Rails app apps/help · website")
  js_app__apps_web --> js_app__packages_lessons
  js_app__packages_lessons -.-> data_store__content_folder_content
  ruby_app__apps_help -.-> data_store__content_folder_content
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Next.js app `apps/web`](js-app/apps-web.md) · website · The website of the school. · uses 1, used by 0
- [Rails app `apps/help`](ruby-app/apps-help.md) · website · The help desk of the shop. · uses 1, used by 0

### Row 2

- [library `packages/lessons`](js-app/packages-lessons.md) · Reads the lessons. · uses 1, used by 1

### Row 3

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `1 .md, 1 .yml`. · uses 0, used by 2
