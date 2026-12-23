---
type: Part
title: "folder src/Mail"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Symfony app `library`](../../@root.md) › [folder `src`](../src.md) › folder `src/Mail`

# folder `src/Mail`

- Kind: folder
- Code: [`src/Mail/ReminderMailer.php`](../../../../../src/Mail/ReminderMailer.php)

## What it does

No description yet.

## Entry points and pages

- Page `mail/reminder.html.twig` · [PHP file `src/Mail/ReminderMailer.php`](+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.html.twig`](../../../../../templates/mail/reminder.html.twig)
- Page `mail/reminder.txt.twig` · [PHP file `src/Mail/ReminderMailer.php`](+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.txt.twig`](../../../../../templates/mail/reminder.txt.twig)

## Uses

None.

## Used by

- [Symfony commands `src/Command`](+c+ommand.md) · exact · 1 relation of a part inside · [`src/Command/RemindCommand.php:5`](../../../../../src/Command/RemindCommand.php#L5)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]
  php_app___Aroot__src___Pm_Pail["folder Mail"]:::this
  php_app___Aroot__src___Pc_Pommand --> php_app___Aroot__src___Pm_Pail
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]:::outside
  subgraph php_app___Aroot__src___Pm_Pail ["folder Mail"]
    php_app___Aroot__src___Pm_Pail___Pr_Peminder_Pm_Pailer_T2ephp["PHP file ReminderMailer.php"]
  end
  php_app___Aroot__src___Pc_Pommand --> php_app___Aroot__src___Pm_Pail___Pr_Peminder_Pm_Pailer_T2ephp
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Mail/ReminderMailer.php`](+m+ail/+r+eminder+m+ailer~2ephp.md) · Reminds a reader of a book that is late. · uses 0, used by 1
