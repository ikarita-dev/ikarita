---
type: Part
title: "Ruby file app/mailers/repair_mailer.rb"
description: "Tells a customer that the bike is ready, and reminds them to collect it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails mailers `app/mailers`](../mailers.md) › Ruby file `app/mailers/repair_mailer.rb`

# Ruby file `app/mailers/repair_mailer.rb`

- Kind: Ruby file
- Code: [`app/mailers/repair_mailer.rb`](../../../../../../app/mailers/repair_mailer.rb)
- Base class: `ApplicationMailer`

## What it does

> Tells a customer that the bike is ready, and reminds them to collect it.

## Entry points and pages

- Page `repair_mailer/ready.html.erb` · [`app/views/repair_mailer/ready.html.erb`](../../../../../../app/views/repair_mailer/ready.html.erb)
- Page `repair_mailer/reminder.html.erb` · [`app/views/repair_mailer/reminder.html.erb`](../../../../../../app/views/repair_mailer/reminder.html.erb)

## Uses

- [templates `app/views`](../views.md) · exact · 1 relation of a part inside · [`app/mailers/repair_mailer.rb:3`](../../../../../../app/mailers/repair_mailer.rb#L3)

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/repairs_controller.rb:39`](../../../../../../app/controllers/repairs_controller.rb#L39)
- [Rails jobs `app/jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:7`](../../../../../../app/jobs/collection_reminder_job.rb#L7)

## Addresses to check

- `/repairs/:id/finish`

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers__repair_Umailer_T2erb["Ruby file repair_mailer.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  ruby_app___Aroot__app__mailers__repair_Umailer_T2erb --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__repair_Umailer_T2erb
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__mailers__repair_Umailer_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
