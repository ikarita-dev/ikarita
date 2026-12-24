---
type: Part
title: "folder src"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Symfony app `library`](../@root.md) › folder `src`

# folder `src`

- Kind: folder
- Code: [`src/Command/CountCommand.php`](../../../../src/Command/CountCommand.php)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [PHP file `src/Controller/HomeController.php`](src/+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`src/Controller/HomeController.php:12`](../../../../src/Controller/HomeController.php#L12)
- REST `ANY /legacy` · [PHP file `src/Controller/LegacyController.php`](src/+c+ontroller/+l+egacy+c+ontroller~2ephp.md) · [`src/Controller/LegacyController.php:14`](../../../../src/Controller/LegacyController.php#L14)
- REST `DELETE /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../../src/Controller/BookController.php#L32)
- REST `GET /books` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../../src/Controller/BookController.php#L20)
- REST `GET /books/page/{page}` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:20`](../../../../src/Controller/BookController.php#L20)
- REST `GET /books/{slug}` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:26`](../../../../src/Controller/BookController.php#L26)
- REST `GET /desk/returns` · [PHP file `src/Desk/ReturnController.php`](src/+d+esk/+r+eturn+c+ontroller~2ephp.md) · [`src/Desk/ReturnController.php:12`](../../../../src/Desk/ReturnController.php#L12)
- REST `GET /opening/{day?}` · [PHP file `src/Info/OpeningHours.php`](src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:12`](../../../../src/Info/OpeningHours.php#L12)
- REST `HEAD /opening/{day?}` · [PHP file `src/Info/OpeningHours.php`](src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:12`](../../../../src/Info/OpeningHours.php#L12)
- REST `POST /books/{id}/loan` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`src/Controller/BookController.php:32`](../../../../src/Controller/BookController.php#L32)
- REST `POST /check` · [PHP file `src/Info/OpeningHours.php`](src/+i+nfo/+o+pening+h+ours~2ephp.md) · [`src/Info/OpeningHours.php:17`](../../../../src/Info/OpeningHours.php#L17)
- CLI `app:count` · [PHP file `src/Command/CountCommand.php`](src/+c+ommand/+c+ount+c+ommand~2ephp.md) · [`src/Command/CountCommand.php:7`](../../../../src/Command/CountCommand.php#L7)
- CLI `app:remind` · [PHP file `src/Command/RemindCommand.php`](src/+c+ommand/+r+emind+c+ommand~2ephp.md) · [`src/Command/RemindCommand.php:10`](../../../../src/Command/RemindCommand.php#L10)
- CLI `loan:close` · [PHP file `src/Command/LoanCommands.php`](src/+c+ommand/+l+oan+c+ommands~2ephp.md) · [`src/Command/LoanCommands.php:10`](../../../../src/Command/LoanCommands.php#L10)
- Page `book/list.html.twig` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/list.html.twig`](../../../../templates/book/list.html.twig)
- Page `book/show.html.twig` · [PHP file `src/Controller/BookController.php`](src/+c+ontroller/+b+ook+c+ontroller~2ephp.md) · [`templates/book/show.html.twig`](../../../../templates/book/show.html.twig)
- Page `desk/returns.html.twig` · [PHP file `src/Desk/ReturnController.php`](src/+d+esk/+r+eturn+c+ontroller~2ephp.md) · [`templates/desk/returns.html.twig`](../../../../templates/desk/returns.html.twig)
- Page `home.html.twig` · [PHP file `src/Controller/HomeController.php`](src/+c+ontroller/+h+ome+c+ontroller~2ephp.md) · [`templates/home.html.twig`](../../../../templates/home.html.twig)
- Page `mail/reminder.html.twig` · [PHP file `src/Mail/ReminderMailer.php`](src/+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.html.twig`](../../../../templates/mail/reminder.html.twig)
- Page `mail/reminder.txt.twig` · [PHP file `src/Mail/ReminderMailer.php`](src/+m+ail/+r+eminder+m+ailer~2ephp.md) · [`templates/mail/reminder.txt.twig`](../../../../templates/mail/reminder.txt.twig)

## Uses

None.

## Used by

- [browser code `assets`](assets.md) · approximate · 1 relation of a part inside · [`assets/loans/index.js:3`](../../../../assets/loans/index.js#L3)

## Neighbours

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]
  php_app___Aroot__src["folder src"]:::this
  php_app___Aroot__assets -.-> php_app___Aroot__src
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  php_app___Aroot__assets["browser code assets"]:::outside
  subgraph php_app___Aroot__src ["folder src"]
    php_app___Aroot__src___Pk_Pernel_T2ephp["PHP file Kernel.php"]
    php_app___Aroot__src___Pc_Pommand["Symfony commands Command"]
    php_app___Aroot__src___Pc_Pontroller["Symfony controllers Controller"]
    php_app___Aroot__src___Pd_Pesk["folder Desk"]
    php_app___Aroot__src___Pi_Pnfo["folder Info"]
    php_app___Aroot__src___Pm_Pail["folder Mail"]
  end
  php_app___Aroot__assets -.-> php_app___Aroot__src___Pc_Pontroller
  php_app___Aroot__src___Pc_Pommand --> php_app___Aroot__src___Pm_Pail
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [PHP file `src/Kernel.php`](src/+k+ernel~2ephp.md) · No description yet. · uses 0, used by 0
- [Symfony commands `src/Command`](src/+c+ommand.md) · No description yet. · uses 1, used by 0
- [Symfony controllers `src/Controller`](src/+c+ontroller.md) · No description yet. · uses 0, used by 1
- [folder `src/Desk`](src/+d+esk.md) · No description yet. · uses 0, used by 0
- [folder `src/Info`](src/+i+nfo.md) · No description yet. · uses 0, used by 0

### Row 2

- [folder `src/Mail`](src/+m+ail.md) · No description yet. · uses 0, used by 1
