---
type: Part
title: "Ruby file app/jobs/collection_reminder_job.rb"
description: "Each morning, writes to the customers whose bike has been ready for a week."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [Rails app `.`](../../../@root.md) › [folder `app`](../../app.md) › [Rails jobs `app/jobs`](../jobs.md) › Ruby file `app/jobs/collection_reminder_job.rb`

# Ruby file `app/jobs/collection_reminder_job.rb`

- Kind: Ruby file
- Code: [`app/jobs/collection_reminder_job.rb`](../../../../../../app/jobs/collection_reminder_job.rb)
- Base class: `ApplicationJob`

## What it does

> Each morning, writes to the customers whose bike has been ready for a week.

## Entry points and pages

None.

## Uses

- [Rails mailers `app/mailers`](../mailers.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:7`](../../../../../../app/jobs/collection_reminder_job.rb#L7)
- [Rails models `app/models`](../models.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:6`](../../../../../../app/jobs/collection_reminder_job.rb#L6)

## Used by

- [recurring task `collection_reminder`](../../../../job/recurring-task-collection_reminder.md) · exact · runs `CollectionReminderJob` · [`config/recurring.yml:2`](../../../../../../config/recurring.yml#L2)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]:::outside
  ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb["Ruby file collection_reminder_job.rb"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb
  ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
