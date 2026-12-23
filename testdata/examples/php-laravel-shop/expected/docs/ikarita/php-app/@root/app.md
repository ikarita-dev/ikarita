---
type: Part
title: "folder app"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `shop`](../@root.md) › folder `app`

# folder `app`

- Kind: folder
- Code: [`app/Contracts/Gateway.php`](../../../../app/Contracts/Gateway.php)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 10 parts inside, 0 related parts outside and 13 relations.

```mermaid
flowchart TB
  subgraph php_app___Aroot__app ["folder app"]
    php_app___Aroot__app__helpers_T2ephp["PHP file helpers.php"]
    php_app___Aroot__app___Pc_Pontracts["folder Contracts"]
    php_app___Aroot__app___Pe_Pvents["Laravel events Events"]
    php_app___Aroot__app___Ph_Pttp["folder Http"]
    php_app___Aroot__app___Pj_Pobs["queued jobs Jobs"]
    php_app___Aroot__app___Pl_Pisteners["event listeners Listeners"]
    php_app___Aroot__app___Pm_Podels["Eloquent models Models"]
    php_app___Aroot__app___Po_Pbservers["folder Observers"]
    php_app___Aroot__app___Pp_Providers["service providers Providers"]
    php_app___Aroot__app___Ps_Pervices["folder Services"]
  end
  php_app___Aroot__app___Pe_Pvents --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Ph_Pttp --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pe_Pvents
  php_app___Aroot__app___Pl_Pisteners --> php_app___Aroot__app___Pj_Pobs
  php_app___Aroot__app___Pm_Podels --> php_app___Aroot__app___Po_Pbservers
  php_app___Aroot__app___Po_Pbservers --> php_app___Aroot__app___Pm_Podels
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Pp_Providers --> php_app___Aroot__app___Ps_Pervices
  php_app___Aroot__app___Ps_Pervices -.-> php_app___Aroot__app__helpers_T2ephp
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pc_Pontracts
  php_app___Aroot__app___Ps_Pervices --> php_app___Aroot__app___Pm_Podels
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app/Http`](app/+h+ttp.md) · No description yet. · uses 3, used by 0
- [event listeners `app/Listeners`](app/+l+isteners.md) · No description yet. · uses 2, used by 0
- [service providers `app/Providers`](app/+p+roviders.md) · No description yet. · uses 2, used by 0

### Row 2

- [Laravel events `app/Events`](app/+e+vents.md) · No description yet. · uses 1, used by 2
- [folder `app/Services`](app/+s+ervices.md) · No description yet. · uses 3, used by 2

### Row 3

- [PHP file `app/helpers.php`](app/helpers~2ephp.md) · Small functions that each part of the shop uses. · uses 0, used by 1
- [folder `app/Contracts`](app/+c+ontracts.md) · No description yet. · uses 0, used by 2
- [queued jobs `app/Jobs`](app/+j+obs.md) · No description yet. · uses 0, used by 1
- [Eloquent models `app/Models`](app/+m+odels.md) · No description yet. · uses 1, used by 4
- [folder `app/Observers`](app/+o+bservers.md) · No description yet. · uses 1, used by 1
