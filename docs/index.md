---
okf_version: "0.3"
title: ikarita design record
description: The design record of ikarita, a tool that draws an always-current map of the architecture of one Rust or Go repository. Use it for the decisions, the open questions and the words of the design.
license: MIT OR Apache-2.0
---

# ikarita — knowledge bundle

The design record for ikarita: an open-source tool that keeps a graphic,
always-current view of a codebase's architecture. This bundle is updated as the
design progresses. Nothing is built yet.

## Start here

* [Brief](/brief.md) - The problem, the four questions ikarita answers, and the constraints. The shared understanding between the owner and the agent.
* [Decisions](/decisions.md) - The decisions the owner confirmed, with dates.
* [Glossary](/glossary.md) - The words ikarita uses for the things on its map.
* [Wayfinder map](/wayfinder/map.md) - The route to the spec: the open decisions as tickets, what is not yet specified, and what is out of scope.
* [Prior art](/prior-art.md) - The first list of existing tools. Superseded by the answer of ticket 01.

## Research

The research notes of the design, made before the spec. Each one answers an
open question of the wayfinder map.

* [Existing tools against the four questions](/research/existing-tools.md) - No existing tool answers all four questions for Rust and Go with no setup.
* [What can be extracted from a Rust repository](/research/rust-extraction.md) - What cargo metadata, parsing, rust-analyzer and rustdoc JSON each give.
* [What can be extracted from a Go repository](/research/go-extraction.md) - What the go command, parsing and a type-check each give.
* [Tools that can draw an interactive architecture view](/research/interactive-view-tools.md) - What GitHub markdown can show, and what one offline HTML file can do.

## Spec

* [ikarita v0 spec — overview](/spec/01a-overview.md) - The spec of ikarita v0, the destination of the wayfinder map. It starts with the overview, which lists each file of the spec in reading order. Status: draft.

## Build

* [Build map — ikarita v0](/build/map.md) - The index of the build of ikarita v0: the destination, the milestones, the branches, the roles and the rules of the work; the steps are tickets in the tickets directory.

## Audits

* [Audit of milestone M1 — 2026-12-13](/audit/2026-12-13-m1-audit.md) - The findings of the audit of milestone M1 of ikarita (the commands map and check) at commit 8773adf, before the first publish: four critical, four major and ten minor findings, each with its proof and a proposal for the fix.

## History

See [log.md](/log.md).
