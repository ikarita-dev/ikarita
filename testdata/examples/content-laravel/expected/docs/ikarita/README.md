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

In [Laravel app `recipes`](php-app/@root.md):

- The way in: [routes `routes`](php-app/@root/routes.md) · URLs: 2
- The code that answers: [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md)
- The pages: [templates `resources/views`](php-app/@root/resources-views.md)

## Addresses to check

A page with the section "Addresses to check" names the addresses that use its file: check them after a change of it. An address that uses it only through an event, a queue or a facade is not in this list.

## What the map did not look for

- PHP code in configuration files
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- classes and functions that a service container, a facade, a hook or a name in a string gives
- content folders that the code names by a path that is not a fixed text
  - [`app/Support/RecipeBook.php:29`](../../app/Support/RecipeBook.php#L29)
- cron jobs of the server: no file of the repository declares them
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the content of Blade, Twig and PHP templates
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

4 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [folder `app`](php-app/@root/app.md) · [`app/Http/Controllers/RecipeController.php`](../../app/Http/Controllers/RecipeController.php)
- [folder `app/Http`](php-app/@root/app/+h+ttp.md) · [`app/Http/Controllers/RecipeController.php`](../../app/Http/Controllers/RecipeController.php)
- [Laravel controllers `app/Http/Controllers`](php-app/@root/app/+h+ttp/+c+ontrollers.md) · [`app/Http/Controllers/RecipeController.php`](../../app/Http/Controllers/RecipeController.php)
- [folder `app/Support`](php-app/@root/app/+s+upport.md) · [`app/Support/RecipeBook.php`](../../app/Support/RecipeBook.php)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]
  php_app___Aroot("Laravel app recipes · website")
  php_app___Aroot -.-> data_store__content_folder_content
  php_app___Aroot -.-> data_store__content_folder_resources_T2fdata
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Laravel app `recipes`](php-app/@root.md) · website · The recipes of a cook, with one page for each. · uses 2, used by 0

### Row 2

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `3 .md`. · uses 0, used by 1
- [content folder `resources/data`](data-store/content-folder-resources~2fdata.md) · Content folder: files `1 .json`. · uses 0, used by 1
