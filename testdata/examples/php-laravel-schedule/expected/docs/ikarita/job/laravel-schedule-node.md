---
type: Part
title: "Laravel schedule node"
description: "Laravel schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel schedule `node`

# Laravel schedule `node`

- Kind: Laravel schedule
- Role: job
- Code: [`routes/console.php:18`](../../../routes/console.php#L18)

## What it does

- Schedule: `quarterly()`
- Command: `node bin/chart.js`
- Schedule file: [`routes/console.php`](../../../routes/console.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Laravel app `weather`](../php-app/@root.md) · exact · 1 relation of a part inside · [`routes/console.php:18`](../../../routes/console.php#L18)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_node>"Laravel schedule node"]:::this
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule_node --> php_app___Aroot
  classDef this stroke-width:3px
```
