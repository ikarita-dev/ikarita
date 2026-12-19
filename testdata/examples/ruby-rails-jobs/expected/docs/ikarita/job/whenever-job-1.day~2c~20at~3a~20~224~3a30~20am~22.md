---
type: Part
title: "whenever job 1.day, at: \"4:30 am\""
description: "Whenever job."
x-ikarita-format: "1"
---

[Map](../README.md) › whenever job `1.day, at: "4:30 am"`

# whenever job `1.day, at: "4:30 am"`

- Kind: whenever job
- Role: job
- Code: [`config/schedule.rb:2`](../../../config/schedule.rb#L2)

## What it does

- Schedule: `1.day, at: "4:30 am"`
- Command: `runner "Plant.archive_dead"`
- Schedule file: [`config/schedule.rb`](../../../config/schedule.rb)

## Not known from the code

- Whether this schedule runs in production. A deploy can change it.
- Why the app needs this job, beyond what the description of the part that it runs says.
- What happens when the job fails.
- How important it is for the people who use the app.

## Uses

- [Rails app `.`](../ruby-app/@root.md) · exact · runs `runner "Plant.archive_dead"` · [`config/schedule.rb:2`](../../../config/schedule.rb#L2)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  ruby_app___Aroot("Rails app . · website")
  job__whenever_job_1_Dday_T2c_T20at_T3a_T20_T224_T3a30_T20am_T22>"whenever job 1.day, at: #34;4:30 am#34;"]:::this
  job__whenever_job_1_Dday_T2c_T20at_T3a_T20_T224_T3a30_T20am_T22 --> ruby_app___Aroot
  classDef this stroke-width:3px
```
