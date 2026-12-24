---
type: Part
title: "Laravel app recipes"
description: "The recipes of a cook, with one page for each."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `recipes`

# Laravel app `recipes`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: The recipes of a cook, with one page for each.

## Entry points and pages

- REST `GET /recipes` · [PHP file `app/Http/Controllers/RecipeController.php`](@root/app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:16`](../../../app/Http/Controllers/RecipeController.php#L16)
- REST `GET /recipes/{name}` · [PHP file `app/Http/Controllers/RecipeController.php`](@root/app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:21`](../../../app/Http/Controllers/RecipeController.php#L21)
- Page `recipes/index.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](@root/app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/index.blade.php`](../../../resources/views/recipes/index.blade.php)
- Page `recipes/show.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](@root/app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/show.blade.php`](../../../resources/views/recipes/show.blade.php)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/Support/RecipeBook.php:14`](../../../app/Support/RecipeBook.php#L14)
- [content folder `resources/data`](../data-store/content-folder-resources~2fdata.md) · approximate · reads `resources/data`, 1 relation of a part inside · [`app/Support/RecipeBook.php:24`](../../../app/Support/RecipeBook.php#L24)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]
  php_app___Aroot("Laravel app recipes · website"):::this
  php_app___Aroot -.-> data_store__content_folder_content
  php_app___Aroot -.-> data_store__content_folder_resources_T2fdata
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  subgraph php_app___Aroot ["Laravel app recipes · website"]
    php_app___Aroot__app["folder app"]
    php_app___Aroot__routes["routes routes"]
    php_app___Aroot__resources_views["templates resources/views"]
  end
  php_app___Aroot__app -.-> data_store__content_folder_content
  php_app___Aroot__app -.-> data_store__content_folder_resources_T2fdata
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [routes `routes`](@root/routes.md) · Routes. · uses 1, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 3, used by 1
- [templates `resources/views`](@root/resources-views.md) · Templates: files `2 .php`. · uses 0, used by 1
