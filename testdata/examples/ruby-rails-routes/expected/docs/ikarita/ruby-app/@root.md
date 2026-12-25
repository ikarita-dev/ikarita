---
type: Part
title: "Rails app ."
description: "The clinic: patients, appointments and the notes of the staff."
x-ikarita-format: "1"
---

[Map](../README.md) › Rails app `.`

# Rails app `.`

- Kind: Rails app
- Output: website
- Code: [`config/application.rb`](../../../config/application.rb)
- Tags: `devise`, `rails`
- Module: `Clinic`

## What it does

> The clinic: patients, appointments and the notes of the staff.

## Entry points and pages

- REST `ANY /jobs/*` · [`config/routes.rb:37`](../../../config/routes.rb#L37)
- REST `DELETE /notes/:id` · [Ruby file `app/controllers/notes_controller.rb`](@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:7`](../../../app/controllers/notes_controller.rb#L7)
- REST `DELETE /patients/:id` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:19`](../../../app/controllers/patients_controller.rb#L19)
- REST `GET /` · [Ruby file `app/controllers/pages_controller.rb`](@root/app/controllers/pages_controller~2erb.md) · [`app/controllers/pages_controller.rb:3`](../../../app/controllers/pages_controller.rb#L3)
- REST `GET /about` · [Ruby file `app/controllers/pages_controller.rb`](@root/app/controllers/pages_controller~2erb.md) · [`app/controllers/pages_controller.rb:5`](../../../app/controllers/pages_controller.rb#L5)
- REST `GET /admin` · [Ruby file `app/controllers/admin/dashboard_controller.rb`](@root/app/controllers/admin/dashboard_controller~2erb.md) · [`app/controllers/admin/dashboard_controller.rb:4`](../../../app/controllers/admin/dashboard_controller.rb#L4)
- REST `GET /admin/people` · [Ruby file `app/controllers/admin/patients_controller.rb`](@root/app/controllers/admin/patients_controller~2erb.md) · [`app/controllers/admin/patients_controller.rb:4`](../../../app/controllers/admin/patients_controller.rb#L4)
- REST `GET /api/v1/visits` · [Ruby file `app/controllers/api/v1/visits_controller.rb`](@root/app/controllers/api/v1/visits_controller~2erb.md) · [`app/controllers/api/v1/visits_controller.rb:5`](../../../app/controllers/api/v1/visits_controller.rb#L5)
- REST `GET /api/v1/visits/:id` · [Ruby file `app/controllers/api/v1/visits_controller.rb`](@root/app/controllers/api/v1/visits_controller~2erb.md) · [`app/controllers/api/v1/visits_controller.rb:7`](../../../app/controllers/api/v1/visits_controller.rb#L7)
- REST `GET /notes/:id` · [Ruby file `app/controllers/notes_controller.rb`](@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:5`](../../../app/controllers/notes_controller.rb#L5)
- REST `GET /patients` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:3`](../../../app/controllers/patients_controller.rb#L3)
- REST `GET /patients/:id` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:7`](../../../app/controllers/patients_controller.rb#L7)
- REST `GET /patients/:id/edit` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:15`](../../../app/controllers/patients_controller.rb#L15)
- REST `GET /patients/:patient_id/appointments` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/controllers/appointments_controller.rb:3`](../../../app/controllers/appointments_controller.rb#L3)
- REST `GET /patients/:patient_id/appointments/:id` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/controllers/appointments_controller.rb:5`](../../../app/controllers/appointments_controller.rb#L5)
- REST `GET /patients/:patient_id/appointments/calendar` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/controllers/appointments_controller.rb:13`](../../../app/controllers/appointments_controller.rb#L13)
- REST `GET /patients/:patient_id/notes` · [Ruby file `app/controllers/notes_controller.rb`](@root/app/controllers/notes_controller~2erb.md) · [`app/controllers/notes_controller.rb:3`](../../../app/controllers/notes_controller.rb#L3)
- REST `GET /patients/new` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:11`](../../../app/controllers/patients_controller.rb#L11)
- REST `GET /profile` · [Ruby file `app/controllers/staff_controller.rb`](@root/app/controllers/staff_controller~2erb.md) · [`app/controllers/staff_controller.rb:5`](../../../app/controllers/staff_controller.rb#L5)
- REST `GET /staff` · [Ruby file `app/controllers/staff_controller.rb`](@root/app/controllers/staff_controller~2erb.md) · [`app/controllers/staff_controller.rb:3`](../../../app/controllers/staff_controller.rb#L3)
- REST `GET /staff/:staff_id/comments` · [Ruby file `app/controllers/comments_controller.rb`](@root/app/controllers/comments_controller~2erb.md) · [`app/controllers/comments_controller.rb:3`](../../../app/controllers/comments_controller.rb#L3)
- REST `GET /…` · [Ruby file `app/controllers/pages_controller.rb`](@root/app/controllers/pages_controller~2erb.md) · [`app/controllers/pages_controller.rb:2`](../../../app/controllers/pages_controller.rb#L2)
- REST `PATCH /patients/:id` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:17`](../../../app/controllers/patients_controller.rb#L17)
- REST `PATCH /profile` · [Ruby file `app/controllers/staff_controller.rb`](@root/app/controllers/staff_controller~2erb.md) · [`app/controllers/staff_controller.rb:7`](../../../app/controllers/staff_controller.rb#L7)
- REST `POST /patients` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:13`](../../../app/controllers/patients_controller.rb#L13)
- REST `POST /patients/:patient_id/appointments` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/controllers/appointments_controller.rb:7`](../../../app/controllers/appointments_controller.rb#L7)
- REST `POST /patients/:patient_id/appointments/:id/confirm` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/controllers/appointments_controller.rb:11`](../../../app/controllers/appointments_controller.rb#L11)
- REST `POST /staff/:staff_id/comments` · [Ruby file `app/controllers/comments_controller.rb`](@root/app/controllers/comments_controller~2erb.md) · [`app/controllers/comments_controller.rb:5`](../../../app/controllers/comments_controller.rb#L5)
- REST `POST /webhooks/payments` · [Ruby file `app/controllers/payments_controller.rb`](@root/app/controllers/payments_controller~2erb.md) · [`app/controllers/payments_controller.rb:3`](../../../app/controllers/payments_controller.rb#L3)
- REST `PUT /patients/:id` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/controllers/patients_controller.rb:17`](../../../app/controllers/patients_controller.rb#L17)
- REST `PUT /profile` · [Ruby file `app/controllers/staff_controller.rb`](@root/app/controllers/staff_controller~2erb.md) · [`app/controllers/staff_controller.rb:7`](../../../app/controllers/staff_controller.rb#L7)
- REST `PUT /webhooks/payments` · [Ruby file `app/controllers/payments_controller.rb`](@root/app/controllers/payments_controller~2erb.md) · [`app/controllers/payments_controller.rb:3`](../../../app/controllers/payments_controller.rb#L3)
- Page `appointment_mailer/reminder.text.erb` · [Ruby file `app/mailers/appointment_mailer.rb`](@root/app/mailers/appointment_mailer~2erb.md) · [`app/views/appointment_mailer/reminder.text.erb`](../../../app/views/appointment_mailer/reminder.text.erb)
- Page `appointments/index.json.jbuilder` · [Ruby file `app/controllers/appointments_controller.rb`](@root/app/controllers/appointments_controller~2erb.md) · [`app/views/appointments/index.json.jbuilder`](../../../app/views/appointments/index.json.jbuilder)
- Page `pages/about.html.erb` · [Ruby file `app/controllers/pages_controller.rb`](@root/app/controllers/pages_controller~2erb.md) · [`app/views/pages/about.html.erb`](../../../app/views/pages/about.html.erb)
- Page `pages/home.html.erb` · [Ruby file `app/controllers/pages_controller.rb`](@root/app/controllers/pages_controller~2erb.md) · [`app/views/pages/home.html.erb`](../../../app/views/pages/home.html.erb)
- Page `patients/edit.html.erb` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/views/patients/edit.html.erb`](../../../app/views/patients/edit.html.erb)
- Page `patients/index.html.erb` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/views/patients/index.html.erb`](../../../app/views/patients/index.html.erb)
- Page `patients/show.html.erb` · [Ruby file `app/controllers/patients_controller.rb`](@root/app/controllers/patients_controller~2erb.md) · [`app/views/patients/show.html.erb`](../../../app/views/patients/show.html.erb)

## Uses

- [Redis database `Redis`](../data-store/database-redis.md) · exact · package `sidekiq`, and 1 relation of a part inside · [`Gemfile:5`](../../../Gemfile#L5)
- [Rails engine `engines/reports`](engines-reports.md) · exact · package dependency · [`Gemfile:6`](../../../Gemfile#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]
  ruby_app___Aroot("Rails app . · website"):::this
  ruby_app__engines_reports("Rails engine engines/reports · library")
  ruby_app___Aroot --> data_store__database_redis
  ruby_app___Aroot --> ruby_app__engines_reports
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_redis[("Redis database Redis")]:::outside
  subgraph ruby_app___Aroot ["Rails app . · website"]
    ruby_app___Aroot__config["settings config"]
    ruby_app___Aroot__app["folder app"]
  end
  ruby_app___Aroot__config --> data_store__database_redis
  ruby_app___Aroot__config --> ruby_app___Aroot__app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [settings `config`](@root/config.md) · Settings: files `2 .rb`. · uses 2, used by 0

### Row 2

- [folder `app`](@root/app.md) · No description yet. · uses 0, used by 1
