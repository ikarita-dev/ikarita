---
type: Part
title: "Go module tools/mailer"
description: "Command mailer sends the mails of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `tools/mailer`

# Go module `tools/mailer`

- Kind: Go module
- Code: [`tools/mailer/go.mod`](../../../tools/mailer/go.mod)

## What it does

> Command mailer sends the mails of the shop.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module__tools_mailer ["Go module tools/mailer"]
    go_module__tools_mailer___Aroot[["Go package . · binary"]]
    go_module__tools_mailer__send[["Go package send · library"]]
  end
  go_module__tools_mailer___Aroot --> go_module__tools_mailer__send
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `tools/mailer`](tools-mailer/@root.md) · binary · Command mailer sends the mails of the shop. · uses 1, used by 0

### Row 2

- [Go package `tools/mailer/send`](tools-mailer/send.md) · library · Package send sends the daily mail. · uses 0, used by 1
