---
type: Part
title: "folder resources/js/Pages"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Laravel app `bakery`](../../../@root.md) › [folder `resources`](../../resources.md) › [browser code `resources/js`](../js.md) › folder `resources/js/Pages`

# folder `resources/js/Pages`

- Kind: folder
- Code: [`resources/js/Pages/Cakes/Index.vue`](../../../../../../resources/js/Pages/Cakes/Index.vue)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

- [folder `app`](../../app.md) · exact · 1 relation of a part inside · [`app/Http/Controllers/CakeController.php:15`](../../../../../../app/Http/Controllers/CakeController.php#L15)
- [routes `routes`](../../routes.md) · exact · shows `Team.vue` · [`routes/web.php:13`](../../../../../../routes/web.php#L13)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__resources__js___Pp_Pages["folder Pages"]:::this
  php_app___Aroot__app["folder app"]:::outside
  php_app___Aroot__routes["routes routes"]:::outside
  php_app___Aroot__app --> php_app___Aroot__resources__js___Pp_Pages
  php_app___Aroot__routes --> php_app___Aroot__resources__js___Pp_Pages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__app["folder app"]:::outside
  subgraph php_app___Aroot__resources__js___Pp_Pages ["folder Pages"]
    php_app___Aroot__resources__js___Pp_Pages___Pt_Peam_T2evue["Vue component Team.vue"]
    php_app___Aroot__resources__js___Pp_Pages___Pc_Pakes["folder Cakes"]
  end
  php_app___Aroot__app --> php_app___Aroot__resources__js___Pp_Pages___Pc_Pakes
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Vue component `resources/js/Pages/Team.vue`](+p+ages/+t+eam~2evue.md) · The people of the bakery. · uses 0, used by 0
- [folder `resources/js/Pages/Cakes`](+p+ages/+c+akes.md) · No description yet. · uses 0, used by 1
