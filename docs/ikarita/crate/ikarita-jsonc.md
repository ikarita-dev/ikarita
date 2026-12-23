---
type: Part
title: "crate ikarita-jsonc"
description: "The data files of the readers: the parser of JSON and JSONC with the line of each key, a small reader of YAML, and the English plural and singular rules."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-jsonc`

# crate `ikarita-jsonc`

- Kind: crate
- Output: library
- Code: [`crates/jsonc/src/lib.rs`](../../../crates/jsonc/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The data files of the readers: the parser of JSON and JSONC with the line of each key, a small reader of YAML, and the English plural and singular rules.

The doc comment:

> The parser of JSON and JSONC of the readers (06a, "The parse"; 19a):
> JSON with `//` and `/* */` comments and a trailing comma, into a tree
> of values with the line of each key and of each value. The Wrangler
> reader and the TypeScript and JavaScript reader use it; the Wrangler
> reader also makes the same tree from TOML. `yaml` reads the small part
> of YAML that a schedule file and a route file use, and `inflect` has the
> English plural and singular rules (D586).

## Entry points and pages

None.

## Uses

None.

## Used by

- [crate `ikarita-reader-js`](ikarita-reader-js.md) · exact · Cargo dependency, and 5 relations of parts inside · [`crates/reader-js/Cargo.toml:11`](../../../crates/reader-js/Cargo.toml#L11)
- [crate `ikarita-reader-php`](ikarita-reader-php.md) · exact · Cargo dependency, and 4 relations of parts inside · [`crates/reader-php/Cargo.toml:11`](../../../crates/reader-php/Cargo.toml#L11)
- [crate `ikarita-reader-ruby`](ikarita-reader-ruby.md) · exact · Cargo dependency, and 7 relations of parts inside · [`crates/reader-ruby/Cargo.toml:11`](../../../crates/reader-ruby/Cargo.toml#L11)
- [crate `ikarita-reader-wrangler`](ikarita-reader-wrangler.md) · exact · Cargo dependency, `use` line, path in the code, and 4 relations of parts inside · [`crates/reader-wrangler/Cargo.toml:11`](../../../crates/reader-wrangler/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::this
  crate__ikarita_reader_js("crate ikarita-reader-js · library")
  crate__ikarita_reader_php("crate ikarita-reader-php · library")
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library")
  crate__ikarita_reader_wrangler("crate ikarita-reader-wrangler · library")
  crate__ikarita_reader_js --> crate__ikarita_jsonc
  crate__ikarita_reader_php --> crate__ikarita_jsonc
  crate__ikarita_reader_ruby --> crate__ikarita_jsonc
  crate__ikarita_reader_wrangler --> crate__ikarita_jsonc
  classDef this stroke-width:3px
```

## Inside

This part has 4 parts inside, 2 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_ruby("crate ikarita-reader-ruby · library"):::outside
  subgraph crate__ikarita_jsonc ["crate ikarita-jsonc · library"]
    crate__ikarita_jsonc__inflect["module inflect"]
    crate__ikarita_jsonc__json["module json"]
    crate__ikarita_jsonc__tree["module tree"]
    crate__ikarita_jsonc__yaml["module yaml"]
  end
  crate__ikarita_reader_php -.-> crate__ikarita_jsonc__inflect
  crate__ikarita_reader_php -.-> crate__ikarita_jsonc__yaml
  crate__ikarita_reader_ruby -.-> crate__ikarita_jsonc__inflect
  crate__ikarita_reader_ruby -.-> crate__ikarita_jsonc__yaml
  crate__ikarita_jsonc__json -.-> crate__ikarita_jsonc__tree
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-jsonc::inflect`](ikarita-jsonc/inflect.md) · The English inflection rules of Rails (27e, "The inflection rules"; D414): one fixed copy of the default rules of Active Support (plural, singular, irregular, uncountable), and the literal `irregular`, `uncountable` and `acronym` calls of `config/initializers/inflections.rb`. · uses 0, used by 2
- [module `ikarita-jsonc::json`](ikarita-jsonc/json.md) · The parse of JSON and JSONC (06a, "The parse"), for example `wrangler.jsonc`, `package.json` and `tsconfig.json` (19a): JSON with `//` and `/* */` comments and with a trailing comma after the last item of a list or an object, and no other extension. · uses 1, used by 0
- [module `ikarita-jsonc::yaml`](ikarita-jsonc/yaml.md) · A small reader of the YAML of the schedule files (27e, "Jobs from declared schedules"; D418, D470): `config/recurring.yml`, `config/schedule.yml` and `config/sidekiq.yml`. · uses 0, used by 2

### Row 2

- [module `ikarita-jsonc::tree`](ikarita-jsonc/tree.md) · The tree of values of one configuration file (06a, "The parse"): the same shape for TOML, JSON and JSONC, with the line of each key and of each value. · uses 0, used by 1
