---
type: Part
title: "folder src/Controller/Market"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [CakePHP app `market`](../../../@root.md) › [folder `src`](../../src.md) › [CakePHP controllers `src/Controller`](../+c+ontroller.md) › folder `src/Controller/Market`

# folder `src/Controller/Market`

- Kind: folder
- Code: [`src/Controller/Market/BasketsController.php`](../../../../../../src/Controller/Market/BasketsController.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /baskets/add/*` · [PHP file `src/Controller/Market/BasketsController.php`](+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:14`](../../../../../../src/Controller/Market/BasketsController.php#L14)
- REST `ANY /baskets/index/*` · [PHP file `src/Controller/Market/BasketsController.php`](+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:10`](../../../../../../src/Controller/Market/BasketsController.php#L10)
- REST `ANY /baskets/remove-item/*` · [PHP file `src/Controller/Market/BasketsController.php`](+m+arket/+b+askets+c+ontroller~2ephp.md) · [`src/Controller/Market/BasketsController.php:18`](../../../../../../src/Controller/Market/BasketsController.php#L18)
- REST `ANY /fruits/index/*` · [PHP file `src/Controller/Market/FruitsController.php`](+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:10`](../../../../../../src/Controller/Market/FruitsController.php#L10)
- REST `ANY /fruits/ripe/*` · [PHP file `src/Controller/Market/FruitsController.php`](+m+arket/+f+ruits+c+ontroller~2ephp.md) · [`src/Controller/Market/FruitsController.php:14`](../../../../../../src/Controller/Market/FruitsController.php#L14)

## Uses

None.

## Used by

- [settings `config`](../../config.md) · exact · 2 relations of parts inside · [`config/routes.php:16`](../../../../../../config/routes.php#L16)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  php_app___Aroot__src___Pc_Pontroller___Pm_Parket["folder Market"]:::this
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pm_Parket
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__config["settings config"]:::outside
  subgraph php_app___Aroot__src___Pc_Pontroller___Pm_Parket ["folder Market"]
    php_app___Aroot__src___Pc_Pontroller___Pm_Parket___Pb_Paskets_Pc_Pontroller_T2ephp["PHP file BasketsController.php"]
    php_app___Aroot__src___Pc_Pontroller___Pm_Parket___Pf_Pruits_Pc_Pontroller_T2ephp["PHP file FruitsController.php"]
  end
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pm_Parket___Pb_Paskets_Pc_Pontroller_T2ephp
  php_app___Aroot__config --> php_app___Aroot__src___Pc_Pontroller___Pm_Parket___Pf_Pruits_Pc_Pontroller_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Controller/Market/BasketsController.php`](+m+arket/+b+askets+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
- [PHP file `src/Controller/Market/FruitsController.php`](+m+arket/+f+ruits+c+ontroller~2ephp.md) · No description yet. · uses 0, used by 1
