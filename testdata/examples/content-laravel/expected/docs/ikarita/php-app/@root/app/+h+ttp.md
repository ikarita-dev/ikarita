---
type: Part
title: "folder app/Http"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Laravel app `recipes`](../../@root.md) › [folder `app`](../app.md) › folder `app/Http`

# folder `app/Http`

- Kind: folder
- Code: [`app/Http/Controllers/RecipeController.php`](../../../../../app/Http/Controllers/RecipeController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /recipes` · [PHP file `app/Http/Controllers/RecipeController.php`](+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:16`](../../../../../app/Http/Controllers/RecipeController.php#L16)
- REST `GET /recipes/{name}` · [PHP file `app/Http/Controllers/RecipeController.php`](+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:21`](../../../../../app/Http/Controllers/RecipeController.php#L21)
- Page `recipes/index.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/index.blade.php`](../../../../../resources/views/recipes/index.blade.php)
- Page `recipes/show.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](+h+ttp/+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/show.blade.php`](../../../../../resources/views/recipes/show.blade.php)

## Uses

- [folder `app/Support`](+s+upport.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:5`](../../../../../app/Http/Controllers/RecipeController.php#L5)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp["folder Http"]:::this
  php_app___Aroot__app___Ps_Pupport["folder Support"]
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pupport
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app___Ps_Pupport["folder Support"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp ["folder Http"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Ps_Pupport
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Laravel controllers `app/Http/Controllers`](+h+ttp/+c+ontrollers.md) · No description yet. · uses 1, used by 0
