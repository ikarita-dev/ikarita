---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `recipes`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Http/Controllers/RecipeController.php`](../../../../app/Http/Controllers/RecipeController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /recipes` · [PHP file `app/Http/Controllers/RecipeController.php`](app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:16`](../../../../app/Http/Controllers/RecipeController.php#L16)
- REST `GET /recipes/{name}` · [PHP file `app/Http/Controllers/RecipeController.php`](app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:21`](../../../../app/Http/Controllers/RecipeController.php#L21)
- Page `recipes/index.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/index.blade.php`](../../../../resources/views/recipes/index.blade.php)
- Page `recipes/show.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](app/+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/show.blade.php`](../../../../resources/views/recipes/show.blade.php)

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`app/Support/RecipeBook.php:14`](../../../../app/Support/RecipeBook.php#L14)
- [content folder `resources/data`](../../data-store/content-folder-resources~2fdata.md) · approximate · reads `resources/data`, 1 relation of a part inside · [`app/Support/RecipeBook.php:24`](../../../../app/Support/RecipeBook.php#L24)
- [templates `resources/views`](resources-views.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:18`](../../../../app/Http/Controllers/RecipeController.php#L18)

## Used by

- [routes `routes`](routes.md) · exact · 1 relation of a part inside · [`routes/web.php:6`](../../../../routes/web.php#L6)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  php_app___Aroot__app["folder app"]:::this
  php_app___Aroot__routes["routes routes"]
  php_app___Aroot__resources_views["templates resources/views"]
  php_app___Aroot__app -.-> data_store__content_folder_content
  php_app___Aroot__app -.-> data_store__content_folder_resources_T2fdata
  php_app___Aroot__app --> php_app___Aroot__resources_views
  php_app___Aroot__routes --> php_app___Aroot__app
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 4 related parts outside and 5 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_resources_T2fdata[("content folder resources/data")]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__resources_views["templates resources/views"]:::outside
  subgraph php_app___Aroot__app ["folder app"]
    php_app___Aroot__app___Ph_Pttp["folder Http"]
    php_app___Aroot__app___Ps_Pupport["folder Support"]
  end
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pupport
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__resources_views
  php_app___Aroot__app___Ps_Pupport -.-> data_store__content_folder_content
  php_app___Aroot__app___Ps_Pupport -.-> data_store__content_folder_resources_T2fdata
  php_app___Aroot__routes --> php_app___Aroot__app___Ph_Pttp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · No description yet. · uses 2, used by 1

### Row 2

- [folder `app/Support`](app/+s+upport.md) · No description yet. · uses 2, used by 1
