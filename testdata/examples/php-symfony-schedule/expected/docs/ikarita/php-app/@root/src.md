---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `bikes`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Command/RepairCommand.php`](../../../../src/Command/RepairCommand.php)

## What it does

No description yet.

## Entry points and pages

- CLI `bikes:repair` · [PHP file `src/Command/RepairCommand.php`](src/+c+ommand/+r+epair+c+ommand~2ephp.md) · [`src/Command/RepairCommand.php:11`](../../../../src/Command/RepairCommand.php#L11)

## Uses

None.

## Used by

- [Symfony schedule `Cleaner::clean`](../../job/symfony-schedule-+c+leaner~3a~3aclean.md) · exact · 1 relation of a part inside · [`src/Task/Cleaner.php:9`](../../../../src/Task/Cleaner.php#L9)
- [Symfony schedule `CountBikes`](../../job/symfony-schedule-+c+ount+b+ikes.md) · exact · 1 relation of a part inside · [`src/MainSchedule.php:22`](../../../../src/MainSchedule.php#L22)
- [Symfony schedule `bikes:repair`](../../job/symfony-schedule-bikes~3arepair.md) · exact · 1 relation of a part inside · [`src/Command/RepairCommand.php:10`](../../../../src/Command/RepairCommand.php#L10)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src["folder src"]:::this
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::outside
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot__src
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 3 related parts outside and 5 relations.

```mermaid
flowchart TB
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean>"Symfony schedule Cleaner::clean"]:::outside
  job__symfony_schedule__Pc_Pount_Pb_Pikes>"Symfony schedule CountBikes"]:::outside
  job__symfony_schedule_bikes_T3arepair>"Symfony schedule bikes:repair"]:::outside
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp["PHP file MainSchedule.php"]
    php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]
    php_app___Aroot__src___Pm_Pessage["Messenger messages Message"]
    php_app___Aroot__src___Pm_Pessage_Ph_Pandler["message handlers MessageHandler"]
    php_app___Aroot__src___Pt_Pask["folder Task"]
  end
  php_app___Aroot__src___Pm_Pain_Ps_Pchedule_T2ephp --> php_app___Aroot__src___Pm_Pessage
  php_app___Aroot__src___Pm_Pessage_Ph_Pandler --> php_app___Aroot__src___Pm_Pessage
  job__symfony_schedule__Pc_Pleaner_T3a_T3aclean --> php_app___Aroot__src___Pt_Pask
  job__symfony_schedule__Pc_Pount_Pb_Pikes --> php_app___Aroot__src___Pm_Pessage
  job__symfony_schedule_bikes_T3arepair --> php_app___Aroot__src___Pc_Pommand
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/MainSchedule.php`](src/+m+ain+s+chedule~2ephp.md) · No description yet. · uses 1, used by 0
- [Symfony commands `src/Command`](src/+c+ommand.md) · No description yet. · uses 0, used by 1
- [message handlers `src/MessageHandler`](src/+m+essage+h+andler.md) · No description yet. · uses 1, used by 0
- [folder `src/Task`](src/+t+ask.md) · No description yet. · uses 0, used by 1

### Row 2

- [Messenger messages `src/Message`](src/+m+essage.md) · No description yet. · uses 0, used by 3
