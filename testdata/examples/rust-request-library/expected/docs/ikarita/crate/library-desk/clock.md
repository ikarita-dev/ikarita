---
type: Part
title: "module library-desk::clock"
description: "The time as the desk shows it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::clock`

# module `library-desk::clock`

- Kind: module
- Code: [`src/clock.rs`](../../../../src/clock.rs)

## What it does

> The time as the desk shows it.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `library-desk::books`](books.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:7`](../../../../src/books/pages.rs#L7)
- [module `library-desk::members`](members.md) · approximate · `use` line, path in the code · [`src/members/mod.rs:9`](../../../../src/members/mod.rs#L9)
- [module `library-desk::report`](report.md) · approximate · `use` line · [`src/report.rs:3`](../../../../src/report.rs#L3)

Indirect: 6 more parts, through the parts above.

## Addresses to check

- `/books`, `/members`

## Neighbours

```mermaid
flowchart TB
  crate__library_desk__books["module books"]
  crate__library_desk__clock["module clock"]:::this
  crate__library_desk__members["module members"]
  crate__library_desk__report["module report"]
  crate__library_desk__books -.-> crate__library_desk__clock
  crate__library_desk__members -.-> crate__library_desk__clock
  crate__library_desk__report -.-> crate__library_desk__clock
  classDef this stroke-width:3px
```
