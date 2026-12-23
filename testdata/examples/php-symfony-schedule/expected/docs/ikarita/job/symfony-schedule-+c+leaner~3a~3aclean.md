---
type: Part
title: "Symfony schedule Cleaner::clean"
description: "Symfony schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony schedule `Cleaner::clean`

# Symfony schedule `Cleaner::clean`

- Kind: Symfony schedule
- Role: job
- Code: [`src/Task/Cleaner.php:9`](../../../src/Task/Cleaner.php#L9)

## What it does

- Schedule: `1 day`
- Class: `App\Task\Cleaner`
- Schedule file: [`src/Task/Cleaner.php`](../../../src/Task/Cleaner.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Symfony app `bikes`](../php-app/@root.md) · exact · 1 relation of a part inside · [`src/Task/Cleaner.php:9`](../../../src/Task/Cleaner.php#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app bikes · website")
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::this
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot
  classDef this stroke-width:3px
```
