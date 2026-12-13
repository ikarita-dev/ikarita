---
type: Part
title: "crate jobs-admin"
description: "The tool of the staff for the jobs."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `jobs-admin`

# crate `jobs-admin`

- Kind: crate
- Output: binary
- Code: [`jobs-admin/src/main.rs`](../../../jobs-admin/src/main.rs)
- Tags: `clap`

## What it does

> The tool of the staff for the jobs.

## Entry points and pages

- CLI `admin` · [`jobs-admin/src/main.rs:12`](../../../jobs-admin/src/main.rs#L12)
- CLI `admin purge` · [module `jobs-admin::commands`](jobs-admin/commands.md) · [`jobs-admin/src/commands.rs:13`](../../../jobs-admin/src/commands.rs#L13)
- CLI `admin queue pause` · [module `jobs-admin::commands`](jobs-admin/commands.md) · [`jobs-admin/src/commands.rs:41`](../../../jobs-admin/src/commands.rs#L41)
- CLI `admin queue resume` · [module `jobs-admin::commands`](jobs-admin/commands.md) · [`jobs-admin/src/commands.rs:42`](../../../jobs-admin/src/commands.rs#L42)
- CLI `admin run_now` · [module `jobs-admin::commands`](jobs-admin/commands.md) · [`jobs-admin/src/commands.rs:10`](../../../jobs-admin/src/commands.rs#L10)
- CLI `admin show-status` · [module `jobs-admin::commands`](jobs-admin/commands.md) · [`jobs-admin/src/commands.rs:28`](../../../jobs-admin/src/commands.rs#L28)
- CLI `jobs-admin` · [`jobs-admin/src/bin/jobs-check.rs:7`](../../../jobs-admin/src/bin/jobs-check.rs#L7)

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__jobs_admin ["crate jobs-admin · binary"]
    crate__jobs_admin__commands["module commands"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `jobs-admin::commands`](jobs-admin/commands.md) · The commands of the tool of the staff. · uses 0, used by 0
