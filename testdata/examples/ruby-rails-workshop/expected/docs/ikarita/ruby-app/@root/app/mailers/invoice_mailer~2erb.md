---
type: Part
title: "Ruby file app/mailers/invoice_mailer.rb"
description: "Sends an invoice to the customer."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails mailers `app/mailers`](../mailers.md) › Ruby file `app/mailers/invoice_mailer.rb`

# Ruby file `app/mailers/invoice_mailer.rb`

- Kind: Ruby file
- Code: [`app/mailers/invoice_mailer.rb`](../../../../../../app/mailers/invoice_mailer.rb)
- Base class: `ApplicationMailer`

## What it does

> Sends an invoice to the customer.

## Entry points and pages

- Page `invoice_mailer/issued.html.erb` · [`app/views/invoice_mailer/issued.html.erb`](../../../../../../app/views/invoice_mailer/issued.html.erb)

## Uses

- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/mailers/invoice_mailer.rb:3`](../../../../../../app/mailers/invoice_mailer.rb#L3)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/invoices_controller.rb:15`](../../../../../../app/controllers/invoices_controller.rb#L15)

## Addresses to check

- `/repairs/:repair_id/invoice`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb["Ruby file invoice_mailer.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
