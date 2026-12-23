---
type: Part
title: "Laravel controllers app/Http/Controllers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `recipes`](../../../@root.md) › [folder `app`](../../app.md) › [folder `app/Http`](../+h+ttp.md) › Laravel controllers `app/Http/Controllers`

# Laravel controllers `app/Http/Controllers`

- Kind: Laravel controllers
- Code: [`app/Http/Controllers/RecipeController.php`](../../../../../../app/Http/Controllers/RecipeController.php)

## What it does

No description yet.

## Entry points and pages

- REST `GET /recipes` · [PHP file `app/Http/Controllers/RecipeController.php`](+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:16`](../../../../../../app/Http/Controllers/RecipeController.php#L16)
- REST `GET /recipes/{name}` · [PHP file `app/Http/Controllers/RecipeController.php`](+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`app/Http/Controllers/RecipeController.php:21`](../../../../../../app/Http/Controllers/RecipeController.php#L21)
- Page `recipes/index.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/index.blade.php`](../../../../../../resources/views/recipes/index.blade.php)
- Page `recipes/show.blade.php` · [PHP file `app/Http/Controllers/RecipeController.php`](+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · [`resources/views/recipes/show.blade.php`](../../../../../../resources/views/recipes/show.blade.php)

## Uses

- [folder `app/Support`](../+s+upport.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/RecipeController.php:5`](../../../../../../app/Http/Controllers/RecipeController.php#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers["Laravel controllers Controllers"]:::this
  php_app___Aroot__app___Ps_Pupport["folder Support"]:::outside
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers --> php_app___Aroot__app___Ps_Pupport
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app___Ps_Pupport["folder Support"]:::outside
  subgraph php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers ["Laravel controllers Controllers"]
    php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp["PHP file RecipeController.php"]
  end
  php_app___Aroot__app___Ph_Pttp___Pc_Pontrollers___Pr_Pecipe_Pc_Pontroller_T2ephp --> php_app___Aroot__app___Ps_Pupport
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `app/Http/Controllers/RecipeController.php`](+c+ontrollers/+r+ecipe+c+ontroller~2ephp.md) · Shows the list of the recipes and each recipe. · uses 1, used by 0
