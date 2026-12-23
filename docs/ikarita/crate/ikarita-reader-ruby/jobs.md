---
type: Part
title: "module ikarita-reader-ruby::jobs"
description: "The jobs of the declared schedules (27e, \"Jobs from declared schedules\"; D206, D418): the tasks of `config/recurring.yml` of Solid Queue, the keys of the schedule of sidekiq-cron and sidekiq-scheduler, and the `every` blocks of `config/schedule.rb` of whenever."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-ruby`](../ikarita-reader-ruby.md) › module `ikarita-reader-ruby::jobs`

# module `ikarita-reader-ruby::jobs`

- Kind: module
- Code: [`crates/reader-ruby/src/jobs.rs`](../../../../crates/reader-ruby/src/jobs.rs)

## What it does

> The jobs of the declared schedules (27e, "Jobs from declared
> schedules"; D206, D418): the tasks of `config/recurring.yml` of Solid
> Queue, the keys of the schedule of sidekiq-cron and sidekiq-scheduler,
> and the `every` blocks of `config/schedule.rb` of whenever. A job runs
> the file of its class (exact), or the App for a command (21c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:10`](../../../../crates/reader-ruby/src/jobs.rs#L10)
- [module `ikarita-reader-ruby::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:14`](../../../../crates/reader-ruby/src/jobs.rs#L14)
- [module `ikarita-reader-ruby::entries`](entries.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:15`](../../../../crates/reader-ruby/src/jobs.rs#L15)
- [module `ikarita-reader-ruby::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:16`](../../../../crates/reader-ruby/src/jobs.rs#L16)
- [module `ikarita-reader-ruby::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:17`](../../../../crates/reader-ruby/src/jobs.rs#L17)
- [module `ikarita-reader-ruby::parse`](parse.md) · approximate · path in the code · [`crates/reader-ruby/src/jobs.rs:181`](../../../../crates/reader-ruby/src/jobs.rs#L181)
- [module `ikarita-reader-ruby::parts`](parts.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:18`](../../../../crates/reader-ruby/src/jobs.rs#L18)
- [module `ikarita-reader-ruby::paths`](paths.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:19`](../../../../crates/reader-ruby/src/jobs.rs#L19)
- [module `ikarita-reader-ruby::run`](run.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:20`](../../../../crates/reader-ruby/src/jobs.rs#L20)
- [module `ikarita-reader-ruby::word`](word.md) · approximate · `use` line · [`crates/reader-ruby/src/jobs.rs:21`](../../../../crates/reader-ruby/src/jobs.rs#L21)
- [module `ikarita-reader-ruby::yaml`](yaml.md) · approximate · `use` line, path in the code · [`crates/reader-ruby/src/jobs.rs:22`](../../../../crates/reader-ruby/src/jobs.rs#L22)

Indirect: 12 more parts, through the parts above.

## Used by

- [module `ikarita-reader-ruby::facts`](facts.md) · approximate · path in the code · [`crates/reader-ruby/src/facts.rs:294`](../../../../crates/reader-ruby/src/facts.rs#L294)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.
