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

In [Rails app `.`](ruby-app/@root.md):

- The way in: [routes `config/routes.rb`](ruby-app/@root/config/routes~2erb.md) · URLs: 1
- The code that answers: [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through a gem, or through an object that the code does not name, is not in this list.

## What the map did not look for

- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- constants that Ruby finds through an ancestor or by a name in a string
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

3 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `app`](ruby-app/@root/app.md) · [`app/controllers/faqs_controller.rb`](../../app/controllers/faqs_controller.rb)
- [Rails controllers `app/controllers`](ruby-app/@root/app/controllers.md) · [`app/controllers/faqs_controller.rb`](../../app/controllers/faqs_controller.rb)
- [Rails models `app/models`](ruby-app/@root/app/models.md) · [`app/models/faq.rb`](../../app/models/faq.rb)

## The top of the repository

The top of the repository has 2 parts and 1 relation.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  ruby_app___Aroot("Rails app . · website")
  ruby_app___Aroot -.-> data_store__content_folder_content
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Rails app `.`](ruby-app/@root.md) · website · The help desk of the shop. · uses 1, used by 0

### Row 2

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `1 .yml`. · uses 0, used by 1
