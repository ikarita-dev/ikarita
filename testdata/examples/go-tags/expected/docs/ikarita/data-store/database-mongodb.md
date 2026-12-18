---
type: Part
title: "MongoDB database MongoDB"
description: "MongoDB database."
x-ikarita-format: "1"
---

[Map](../README.md) › MongoDB database `MongoDB`

# MongoDB database `MongoDB`

- Kind: MongoDB database
- Code: [`store/store.go:13`](../../../store/store.go#L13)

## Used for

`example.com/tagged ›`

- [Go package `store`](../go-module/@root/store.md): Package store keeps the data in databases. Package `go.mongodb.org/mongo-driver/mongo`.

## What it does

- Package: `go.mongodb.org/mongo-driver/mongo in go.mod`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [Go module `example.com/tagged`](../go-module/@root.md) · exact · 1 relation of a part inside · [`store/store.go:13`](../../../store/store.go#L13)

## Neighbours

```mermaid
flowchart TB
  data_store__database_mongodb[("MongoDB database MongoDB")]:::this
  go_module___Aroot{{"Go module example.com/tagged"}}
  go_module___Aroot --> data_store__database_mongodb
  classDef this stroke-width:3px
```
