---
type: Part
title: "Rails jobs app/jobs"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [Rails app `.`](../../@root.md) › [folder `app`](../app.md) › Rails jobs `app/jobs`

# Rails jobs `app/jobs`

- Kind: Rails jobs
- Code: [`app/jobs/application_job.rb`](../../../../../app/jobs/application_job.rb)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [Rails mailers `app/mailers`](mailers.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:7`](../../../../../app/jobs/collection_reminder_job.rb#L7)
- [Rails models `app/models`](models.md) · approximate · 1 relation of a part inside · [`app/jobs/collection_reminder_job.rb:6`](../../../../../app/jobs/collection_reminder_job.rb#L6)

Indirect: 7 more parts, through the parts above.

## Used by

- [recurring task `collection_reminder`](../../../job/recurring-task-collection_reminder.md) · exact · 1 relation of a part inside · [`config/recurring.yml:2`](../../../../../config/recurring.yml#L2)

## Neighbours

```mermaid
flowchart TB
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]:::outside
  ruby_app___Aroot__app__jobs["Rails jobs jobs"]:::this
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]
  ruby_app___Aroot__app__models["Rails models models"]
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot__app__jobs
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__jobs -.-> ruby_app___Aroot__app__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  job__recurring_task_collection_Ureminder>"recurring task collection_reminder"]:::outside
  ruby_app___Aroot__app__mailers["Rails mailers mailers"]:::outside
  ruby_app___Aroot__app__models["Rails models models"]:::outside
  subgraph ruby_app___Aroot__app__jobs ["Rails jobs jobs"]
    ruby_app___Aroot__app__jobs__application_Ujob_T2erb["Ruby file application_job.rb"]
    ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb["Ruby file collection_reminder_job.rb"]
  end
  job__recurring_task_collection_Ureminder --> ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb
  ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb -.-> ruby_app___Aroot__app__mailers
  ruby_app___Aroot__app__jobs__collection_Ureminder_Ujob_T2erb -.-> ruby_app___Aroot__app__models
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Ruby file `app/jobs/application_job.rb`](jobs/application_job~2erb.md) · The base of each job that runs outside a request. · uses 0, used by 0
- [Ruby file `app/jobs/collection_reminder_job.rb`](jobs/collection_reminder_job~2erb.md) · Each morning, writes to the customers whose bike has been ready for a week. · uses 2, used by 1
