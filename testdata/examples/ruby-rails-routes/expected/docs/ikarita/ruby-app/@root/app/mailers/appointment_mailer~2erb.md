---
type: Part
title: "Ruby file app/mailers/appointment_mailer.rb"
description: "Sends the reminder of an appointment."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails mailers `app/mailers`](../mailers.md) › Ruby file `app/mailers/appointment_mailer.rb`

# Ruby file `app/mailers/appointment_mailer.rb`

- Kind: Ruby file
- Code: [`app/mailers/appointment_mailer.rb`](../../../../../../app/mailers/appointment_mailer.rb)
- Base class: `ApplicationMailer`

## What it does

> Sends the reminder of an appointment.

## Entry points and pages

- Page `appointment_mailer/reminder.text.erb` · [`app/views/appointment_mailer/reminder.text.erb`](../../../../../../app/views/appointment_mailer/reminder.text.erb)

## Uses

None.

## Used by

- [Rails controllers `app/controllers`](../controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:8`](../../../../../../app/controllers/appointments_controller.rb#L8)

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__mailers__appointment_Umailer_T2erb["Ruby file appointment_mailer.rb"]:::this
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__appointment_Umailer_T2erb
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
