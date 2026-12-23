---
type: Part
title: "Symfony schedule bikes:repair"
description: "Symfony schedule."
x-ikarita-format: "1"
---

[Map](../README.md) › Symfony schedule `bikes:repair`

# Symfony schedule `bikes:repair`

- Kind: Symfony schedule
- Role: job
- Code: [`src/Command/RepairCommand.php:10`](../../../src/Command/RepairCommand.php#L10)

## What it does

- Schedule: `30 6 * * *`
- Class: `App\Command\RepairCommand`
- Schedule file: [`src/Command/RepairCommand.php`](../../../src/Command/RepairCommand.php)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Symfony app `bikes`](../php-app/@root.md) · exact · 1 relation of a part inside · [`src/Command/RepairCommand.php:10`](../../../src/Command/RepairCommand.php#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot("Symfony app bikes · website")
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::this
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot
  classDef this stroke-width:3px
```
