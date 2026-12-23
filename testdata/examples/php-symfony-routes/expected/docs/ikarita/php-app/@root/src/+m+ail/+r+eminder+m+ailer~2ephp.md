---
type: Part
title: "PHP file src/Mail/ReminderMailer.php"
description: "Reminds a reader of a book that is late."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Symfony app `library`](../../../@root.md) › [folder `src`](../../src.md) › [folder `src/Mail`](../+m+ail.md) › PHP file `src/Mail/ReminderMailer.php`

# PHP file `src/Mail/ReminderMailer.php`

- Kind: PHP file
- Code: [`src/Mail/ReminderMailer.php`](../../../../../../src/Mail/ReminderMailer.php)

## What it does

> Reminds a reader of a book that is late.

## Entry points and pages

- Page `mail/reminder.html.twig` · [`templates/mail/reminder.html.twig`](../../../../../../templates/mail/reminder.html.twig)
- Page `mail/reminder.txt.twig` · [`templates/mail/reminder.txt.twig`](../../../../../../templates/mail/reminder.txt.twig)

## Uses

None.

## Used by

- [Symfony commands `src/Command`](../+c+ommand.md) · exact · 1 relation of a part inside · [`src/Command/RemindCommand.php:5`](../../../../../../src/Command/RemindCommand.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pm_Pail___Pr_Peminder_Pm_Pailer_T2ephp["PHP file ReminderMailer.php"]:::this
  php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]:::outside
  php_app___Aroot__src___Pc_Pommand --> php_app___Aroot__src___Pm_Pail___Pr_Peminder_Pm_Pailer_T2ephp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
