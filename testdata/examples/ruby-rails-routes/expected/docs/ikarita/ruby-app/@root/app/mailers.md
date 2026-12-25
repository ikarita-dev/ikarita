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

- Page `appointment_mailer/reminder.text.erb` · [Ruby file `app/mailers/appointment_mailer.rb`](mailers/appointment_mailer~2erb.md) · [`app/views/appointment_mailer/reminder.text.erb`](../../../../../app/views/appointment_mailer/reminder.text.erb)

## Uses

- [templates `app/views`](views.md) · exact · 1 relation of a part inside · [`app/mailers/appointment_mailer.rb:3`](../../../../../app/mailers/appointment_mailer.rb#L3)

## Used by

- [Rails controllers `app/controllers`](controllers.md) · approximate · 1 relation of a part inside · [`app/controllers/appointments_controller.rb:8`](../../../../../app/controllers/appointments_controller.rb#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::this
  ruby_app___Aroot__app__views["templates views"]
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__mailers --> ruby_app___Aroot__app__views
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  ruby_app___Aroot__app__controllers["Rails controllers controllers"]:::outside
  ruby_app___Aroot__app__views["templates views"]:::outside
  subgraph ruby_app___Aroot__app__mailers ["Rails mailers mailers"]
    ruby_app___Aroot__app__mailers__application_Umailer_T2erb["Ruby file application_mailer.rb"]
    ruby_app___Aroot__app__mailers__appointment_Umailer_T2erb["Ruby file appointment_mailer.rb"]
  end
  ruby_app___Aroot__app__mailers__appointment_Umailer_T2erb --> ruby_app___Aroot__app__views
  ruby_app___Aroot__app__controllers -.-> ruby_app___Aroot__app__mailers__appointment_Umailer_T2erb
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/mailers/application_mailer.rb`](mailers/application_mailer~2erb.md) · No description yet. · uses 0, used by 0
- [Ruby file `app/mailers/appointment_mailer.rb`](mailers/appointment_mailer~2erb.md) · Sends the reminder of an appointment. · uses 1, used by 1
