---
type: Part
title: "Laravel app weather"
description: "The weather of ten towns, measured each hour."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel app `weather`

# Laravel app `weather`

- Kind: Laravel app
- Output: website
- Code: [`composer.json`](../../../composer.json)
- Tags: `laravel/framework`

## What it does

The `description` in `composer.json`: The weather of ten towns, measured each hour.

Not on the map: 2 configuration files.

## Entry points and pages

- CLI `storms:warn` · [PHP file `app/Console/Commands/WarnOfStorms.php`](@root/app/+c+onsole/+c+ommands/+w+arn+o+f+s+torms~2ephp.md) · [`app/Console/Commands/WarnOfStorms.php:10`](../../../app/Console/Commands/WarnOfStorms.php#L10)
- CLI `towns:count` · [`routes/console.php:7`](../../../routes/console.php#L7)

## Uses

None.

## Used by

- [Laravel schedule `MeasureTowns`](../job/laravel-schedule-+m+easure+t+owns.md) · exact · 1 relation of a part inside · [`bootstrap/app.php:10`](../../../bootstrap/app.php#L10)
- [Laravel schedule `closure at line 16`](../job/laravel-schedule-closure~20at~20line~2016.md) · exact · runs `closure at line 16` · [`routes/console.php:16`](../../../routes/console.php#L16)
- [Laravel schedule `node`](../job/laravel-schedule-node.md) · exact · runs `node bin/chart.js` · [`routes/console.php:18`](../../../routes/console.php#L18)
- [Laravel schedule `prune old measures`](../job/laravel-schedule-prune~20old~20measures.md) · exact · runs `model:prune` · [`routes/console.php:15`](../../../routes/console.php#L15)
- [Laravel schedule `storms:warn`](../job/laravel-schedule-storms~3awarn.md) · exact · 1 relation of a part inside · [`routes/console.php:11`](../../../routes/console.php#L11)
- [Laravel schedule `towns:count`](../job/laravel-schedule-towns~3acount.md) · exact · runs `towns:count` · [`routes/console.php:7`](../../../routes/console.php#L7)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  job__laravel_schedule__Pm_Peasure_Pt_Powns>"Laravel schedule MeasureTowns"]:::outside
  job__laravel_schedule_storms_T3awarn>"Laravel schedule storms:warn"]:::outside
  subgraph php_app___Aroot ["Laravel app weather · website"]
    php_app___Aroot__app["folder app"]
  end
  job__laravel_schedule__Pm_Peasure_Pt_Powns --> php_app___Aroot__app
  job__laravel_schedule_storms_T3awarn --> php_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [folder `app`](@root/app.md) · No description yet. · uses 0, used by 2
