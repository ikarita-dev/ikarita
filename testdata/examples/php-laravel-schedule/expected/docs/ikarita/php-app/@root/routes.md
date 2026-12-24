---
type: Part
title: "routes routes"
description: "Routes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Laravel app `weather`](../@root.md) › routes `routes`

# routes `routes`

- Kind: routes
- Code: [`routes/console.php`](../../../../routes/console.php)

## What it does

- URLs: `0`

## Entry points and pages

- CLI `towns:count` · [`routes/console.php:7`](../../../../routes/console.php#L7)

## Uses

None.

## Used by

- [Laravel schedule `closure at line 16`](../../job/laravel-schedule-closure~20at~20line~2016.md) · exact · runs `closure at line 16` · [`routes/console.php:16`](../../../../routes/console.php#L16)
- [Laravel schedule `node`](../../job/laravel-schedule-node.md) · exact · runs `node bin/chart.js` · [`routes/console.php:18`](../../../../routes/console.php#L18)
- [Laravel schedule `prune old measures`](../../job/laravel-schedule-prune~20old~20measures.md) · exact · runs `model:prune` · [`routes/console.php:15`](../../../../routes/console.php#L15)
- [Laravel schedule `towns:count`](../../job/laravel-schedule-towns~3acount.md) · exact · runs `towns:count` · [`routes/console.php:7`](../../../../routes/console.php#L7)

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_closure_T20at_T20line_T2016>"Laravel schedule closure at line 16"]:::outside
  job__laravel_schedule_node>"Laravel schedule node"]:::outside
  job__laravel_schedule_prune_T20old_T20measures>"Laravel schedule prune old measures"]:::outside
  job__laravel_schedule_towns_T3acount>"Laravel schedule towns:count"]:::outside
  php_app___Aroot__routes["routes routes"]:::this
  job__laravel_schedule_closure_T20at_T20line_T2016 --> php_app___Aroot__routes
  job__laravel_schedule_node --> php_app___Aroot__routes
  job__laravel_schedule_prune_T20old_T20measures --> php_app___Aroot__routes
  job__laravel_schedule_towns_T3acount --> php_app___Aroot__routes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
