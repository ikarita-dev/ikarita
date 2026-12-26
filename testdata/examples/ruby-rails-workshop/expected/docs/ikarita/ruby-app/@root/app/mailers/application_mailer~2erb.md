---
type: Part
title: "Ruby file app/mailers/application_mailer.rb"
description: "The sender and the layout of each e-mail."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails mailers `app/mailers`](../mailers.md) › Ruby file `app/mailers/application_mailer.rb`

# Ruby file `app/mailers/application_mailer.rb`

- Kind: Ruby file
- Code: [`app/mailers/application_mailer.rb`](../../../../../../app/mailers/application_mailer.rb)

## What it does

> The sender and the layout of each e-mail.

## Entry points and pages

None.

## Uses

- [view helpers `app/helpers`](../helpers.md) · approximate · 1 relation of a part inside · [`app/mailers/application_mailer.rb:3`](../../../../../../app/mailers/application_mailer.rb#L3)
- [e-mail server `SMTP`](../../../../outside-service/service-smtp.md) · exact · package `actionmailer` · [`app/mailers/application_mailer.rb:2`](../../../../../../app/mailers/application_mailer.rb#L2)

## Used by

None.

## Addresses to check

- `/repairs/:id/finish`, `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers__application_Umailer_T2erb["Ruby file application_mailer.rb"]:::this
  ruby_app___Aroot__app__helpers["view helpers helpers"]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  ruby_app___Aroot__app__mailers__application_Umailer_T2erb -.-> ruby_app___Aroot__app__helpers
  ruby_app___Aroot__app__mailers__application_Umailer_T2erb --> outside_service__service_smtp
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
