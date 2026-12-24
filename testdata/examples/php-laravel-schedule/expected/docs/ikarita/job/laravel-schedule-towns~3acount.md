---
type: Part
title: "Laravel schedule towns:count"
description: "Laravel schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Laravel schedule `towns:count`

# Laravel schedule `towns:count`

- Kind: Laravel schedule
- Role: job
- Code: [`routes/console.php:7`](../../../routes/console.php#L7)

## What it does

- Schedule: `daily()`
- Command: `towns:count`
- Schedule file: [`routes/console.php`](../../../routes/console.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Laravel app `weather`](../php-app/@root.md) · exact · 1 relation of a part inside · [`routes/console.php:7`](../../../routes/console.php#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  job__laravel_schedule_towns_T3acount>"Laravel schedule towns:count"]:::this
  php_app___Aroot("Laravel app weather · website")
  job__laravel_schedule_towns_T3acount --> php_app___Aroot
  classDef this stroke-width:3px
```
