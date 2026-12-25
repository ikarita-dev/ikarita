---
type: Part
title: "Rails mailers app/mailers"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails mailers `app/mailers`

# Rails mailers `app/mailers`

- Kind: Rails mailers
- Code: [`app/mailers/application_mailer.rb`](../../../../../app/mailers/application_mailer.rb)

## What it does

No description yet.

## Entry points and pages

- Page `invoice_mailer/issued.html.erb` · [Ruby file `app/mailers/invoice_mailer.rb`](mailers/invoice_mailer~2erb.md) · [`app/views/invoice_mailer/issued.html.erb`](../../../../../app/views/invoice_mailer/issued.html.erb)
- Page `repair_mailer/ready.html.erb` · [Ruby file `app/mailers/repair_mailer.rb`](mailers/repair_mailer~2erb.md) · [`app/views/repair_mailer/ready.html.erb`](../../../../../app/views/repair_mailer/ready.html.erb)
- Page `repair_mailer/reminder.html.erb` · [Ruby file `app/mailers/repair_mailer.rb`](mailers/repair_mailer~2erb.md) · [`app/views/repair_mailer/reminder.html.erb`](../../../../../app/views/repair_mailer/reminder.html.erb)

## Uses

- [view helpers `app/helpers`](helpers.md) · approximate · 1 relation of a part inside · [`app/mailers/application_mailer.rb:3`](../../../../../app/mailers/application_mailer.rb#L3)
- [e-mail server `SMTP`](../../../outside-service/service-smtp.md) · exact · 1 relation of a part inside · [`app/mailers/application_mailer.rb:2`](../../../../../app/mailers/application_mailer.rb#L2)
- [templates `app/views`](views.md) · exact · 2 relations of parts inside · [`app/mailers/invoice_mailer.rb:3`](../../../../../app/mailers/invoice_mailer.rb#L3)

Indirect: 3 more parts, through the parts above.

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 2 relations of parts inside · [`app/controllers/invoices_controller.rb:15`](../../../../../app/controllers/invoices_controller.rb#L15)
- [Rails jobs `app/jobs`](jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:7`](../../../../../app/jobs/collection_reminder_job.rb#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__helpers["view helpers helpers"]
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::this
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  ruby_app___Aroot__app__views["templates views"]
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__mailers -.-> ruby_app___Aroot__app__helpers
  ruby_app___Aroot__app__mailers --> outside_service__service_smtp
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 5 related parts outside and 7 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__helpers["view helpers helpers"]:::outside
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::outside
  outside_service__service_smtp[/"e-mail server SMTP"/]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  subgraph ruby_app___Aroot__app__mailers ["Rails mailers mailers"]
    ruby_app___Aroot__app__mailers__application_Umailer_T2erb["Ruby file application_mailer.rb"]
    ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb["Ruby file invoice_mailer.rb"]
    ruby_app___Aroot__app__mailers__repair_Umailer_T2erb["Ruby file repair_mailer.rb"]
  end
  ruby_app___Aroot__app__mailers__application_Umailer_T2erb -.-> ruby_app___Aroot__app__helpers
  ruby_app___Aroot__app__mailers__application_Umailer_T2erb --> outside_service__service_smtp
  ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__mailers__repair_Umailer_T2erb --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__invoice_Umailer_T2erb
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__repair_Umailer_T2erb
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__mailers__repair_Umailer_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/mailers/application_mailer.rb`](mailers/application_mailer~2erb.md) · The sender and the layout of each e-mail. · uses 2, used by 0
- [Ruby file `app/mailers/invoice_mailer.rb`](mailers/invoice_mailer~2erb.md) · Sends an invoice to the customer. · uses 1, used by 1
- [Ruby file `app/mailers/repair_mailer.rb`](mailers/repair_mailer~2erb.md) · Tells a customer that the bike is ready, and reminds them to collect it. · uses 1, used by 2
