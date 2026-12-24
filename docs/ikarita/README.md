---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.1.0-alpha.25"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- JavaScript and TypeScript files outside a package and a website
  - [`crates/view/files/ground.js`](../../crates/view/files/ground.js)
  - [`share-service/assets/site/site.js`](../../share-service/assets/site/site.js)
- Rust code inside macro calls
- Rust relations through a re-export, a glob import or a method call
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- addresses whose host is not a fixed text
  - [`src/commands/open/served.rs:62`](../../src/commands/open/served.rs#L62)
  - [`src/serve/routes.rs:123`](../../src/serve/routes.rs#L123)
  - [`src/sharing/address.rs:16`](../../src/sharing/address.rs#L16)
- calls over the network with no fixed address or path in the code
- calls through a trait
- content folders that the code names by a path that is not a fixed text
  - [`crates/core/src/source.rs:44`](../../crates/core/src/source.rs#L44)
  - [`crates/exec/src/call.rs:162`](../../crates/exec/src/call.rs#L162)
  - [`crates/model/src/code_files.rs:135`](../../crates/model/src/code_files.rs#L135)
  - [`crates/model/src/code_files/files.rs:64`](../../crates/model/src/code_files/files.rs#L64)
  - [`crates/reader-go/src/lib.rs:105`](../../crates/reader-go/src/lib.rs#L105)
  - [`crates/reader-go/src/package.rs:38`](../../crates/reader-go/src/package.rs#L38)
  - [`crates/reader-go/src/patterns/source.rs:105`](../../crates/reader-go/src/patterns/source.rs#L105)
  - [`crates/reader-js/src/child.rs:127`](../../crates/reader-js/src/child.rs#L127)
  - [`crates/reader-js/src/lib.rs:141`](../../crates/reader-js/src/lib.rs#L141)
  - [`crates/reader-ruby/src/child.rs:114`](../../crates/reader-ruby/src/child.rs#L114)
  - [`crates/reader-rust/src/child.rs:156`](../../crates/reader-rust/src/child.rs#L156)
  - [`crates/reader-rust/src/lib.rs:91`](../../crates/reader-rust/src/lib.rs#L91)
  - [`crates/reader-wrangler/src/lib.rs:159`](../../crates/reader-wrangler/src/lib.rs#L159)
  - [`src/agents.rs:79`](../../src/agents.rs#L79)
  - [`src/commands.rs:221`](../../src/commands.rs#L221)
  - [`src/commands/open/page_file.rs:97`](../../src/commands/open/page_file.rs#L97)
  - [`src/comment_reader.rs:100`](../../src/comment_reader.rs#L100)
  - [`src/compare.rs:83`](../../src/compare.rs#L83)
  - [`src/description_file.rs:98`](../../src/description_file.rs#L98)
  - [`src/folder.rs:130`](../../src/folder.rs#L130)
  - [`src/history/ages/cache.rs:72`](../../src/history/ages/cache.rs#L72)
  - [`src/history/ages/calls.rs:41`](../../src/history/ages/calls.rs#L41)
  - [`src/history/looks.rs:95`](../../src/history/looks.rs#L95)
  - [`src/history/map_cache.rs:66`](../../src/history/map_cache.rs#L66)
  - [`src/history/old_map.rs:118`](../../src/history/old_map.rs#L118)
  - [`src/hook/events.rs:144`](../../src/hook/events.rs#L144)
  - [`src/hook/replace.rs:35`](../../src/hook/replace.rs#L35)
  - [`src/merge_driver.rs:33`](../../src/merge_driver.rs#L33)
  - [`src/serve/describe.rs:46`](../../src/serve/describe.rs#L46)
  - [`src/settings.rs:39`](../../src/settings.rs#L39)
  - [`src/setup.rs:54`](../../src/setup.rs#L54)
  - [`src/setup/ci_job.rs:110`](../../src/setup/ci_job.rs#L110)
  - [`src/sharing/record.rs:120`](../../src/sharing/record.rs#L120)
  - [`src/write.rs:177`](../../src/write.rs#L177)
  - [`xtask/src/exceptions.rs:30`](../../xtask/src/exceptions.rs#L30)
  - [`xtask/src/files.rs:54`](../../xtask/src/files.rs#L54)
  - [`xtask/src/readme.rs:81`](../../xtask/src/readme.rs#L81)
  - [`xtask/src/site.rs:89`](../../xtask/src/site.rs#L89)
  - [`xtask/src/view.rs:100`](../../xtask/src/view.rs#L100)
- entry points of frameworks with no pattern
- environment variables with a name that is not a fixed text
  - [`src/main.rs:11`](../../src/main.rs#L11)
- other Wrangler bindings
  - [`share-service/wrangler.toml:28`](../../share-service/wrangler.toml#L28)
  - [`share-service/wrangler.toml:78`](../../share-service/wrangler.toml#L78)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services that the code reaches by an address from configuration or a variable
- static folders of Rust code in a library other than tower-http, Actix, Rocket, Warp, rust-embed and include_dir
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- variables and secrets of a Worker
  - [`share-service/wrangler.toml:60`](../../share-service/wrangler.toml#L60)
  - [`share-service/wrangler.toml:69`](../../share-service/wrangler.toml#L69)
- which Rust code a cfg condition or a feature turns off
- worker::Router routes that are not in one chain from Router::new

## Languages that the map cannot read

- Shell: 2 files

## Descriptions

7 of 666 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [module `ikarita-model::values::station`](crate/ikarita-model/values/station.md) · [`crates/model/src/values/station.rs`](../../crates/model/src/values/station.rs)
- [module `ikarita-reader-php::parse::setting_names`](crate/ikarita-reader-php/parse/setting_names.md) · [`crates/reader-php/src/parse/setting_names.rs`](../../crates/reader-php/src/parse/setting_names.rs)
- [module `ikarita-reader-php::request::folders`](crate/ikarita-reader-php/request/folders.md) · [`crates/reader-php/src/request/folders.rs`](../../crates/reader-php/src/request/folders.rs)
- [module `ikarita-reader-php::request::lines`](crate/ikarita-reader-php/request/lines.md) · [`crates/reader-php/src/request/lines.rs`](../../crates/reader-php/src/request/lines.rs)
- [module `ikarita-reader-php::request::settings`](crate/ikarita-reader-php/request/settings.md) · [`crates/reader-php/src/request/settings.rs`](../../crates/reader-php/src/request/settings.rs)
- [module `ikarita-reader-php::request::stations`](crate/ikarita-reader-php/request/stations.md) · [`crates/reader-php/src/request/stations.rs`](../../crates/reader-php/src/request/stations.rs)
- [module `ikarita-reader-php::request::templates`](crate/ikarita-reader-php/request/templates.md) · [`crates/reader-php/src/request/templates.rs`](../../crates/reader-php/src/request/templates.rs)

## The top of the repository

The top of the repository has 22 parts and 37 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [cron trigger `ikarita-share`](job/cron-trigger-ikarita-share.md) · Cron trigger. · uses 1, used by 0

### Row 2

- [crate `ikarita`](crate/ikarita.md) · library, binary · The map of your code: a CLI tool that writes an always-current graphic view of the architecture of a Rust, Go, TypeScript, JavaScript, Ruby, PHP or Python repository. · uses 14, used by 0
- [crate `ikarita-share-service`](crate/ikarita-share-service.md) · Worker · The share service: one Cloudflare Worker that stores and serves locked snapshots. · uses 2, used by 1
- [crate `xtask`](crate/xtask.md) · binary · The tasks of the repository. · uses 2, used by 0

### Row 3

- [crate `ikarita-git`](crate/ikarita-git.md) · library · Each call of git, as a typed function. · uses 1, used by 1

### Row 4

- [crate `ikarita-core`](crate/ikarita-core.md) · library · From the facts of the readers to the map data, the levels, the change, the impact, the places and the pages of the committed map. · uses 1, used by 1
- [crate `ikarita-exec`](crate/ikarita-exec.md) · library · The only code that starts an outside program, with its time limit and its environment. · uses 1, used by 2
- [crate `ikarita-reader-go`](crate/ikarita-reader-go.md) · library · The Go reader: modules, packages, imports and patterns of a Go repository. · uses 1, used by 1
- [crate `ikarita-reader-js`](crate/ikarita-reader-js.md) · library · The TypeScript and JavaScript reader: the Apps, their folders and files, and the imports of a repository. · uses 2, used by 1
- [crate `ikarita-reader-php`](crate/ikarita-reader-php.md) · library · The PHP reader: the Laravel, Symfony and CakePHP apps, the Composer packages and the PHP websites of a repository, their folders and files, and the class names between them. · uses 2, used by 1
- [crate `ikarita-reader-python`](crate/ikarita-reader-python.md) · library · Reads the Python code of a repository: the Django, FastAPI and Flask apps, the packages and the scripts, their folders and files, the imports between them, and the services and databases that they use. · uses 1, used by 1

### Row 5

- [crate `ikarita-reader-ruby`](crate/ikarita-reader-ruby.md) · library · The Ruby reader: the gems, Rails apps and Rack apps of a repository, their folders and files, and the requires and constants between them. · uses 2, used by 1
- [crate `ikarita-reader-rust`](crate/ikarita-reader-rust.md) · library · The Rust reader: crates, modules, relations and patterns of a Rust repository. · uses 1, used by 1
- [crate `ikarita-reader-wrangler`](crate/ikarita-reader-wrangler.md) · library · The Wrangler reader: the data stores of a Wrangler file. · uses 2, used by 1
- [crate `ikarita-share`](crate/ikarita-share.md) · library · The share format: the API version 1 and the layout of the locked bytes, with the lock as an option. · uses 1, used by 2
- [crate `ikarita-view`](crate/ikarita-view.md) · library · The view: the HTML, the style and the script of the interactive page, without data. · uses 2, used by 2

### Row 6

- [crate `ikarita-jsonc`](crate/ikarita-jsonc.md) · library · The data files of the readers: the parser of JSON and JSONC with the line of each key, a small reader of YAML, and the English plural and singular rules. · uses 0, used by 4
- [crate `ikarita-model`](crate/ikarita-model.md) · library · The map data, its JSON form, the stable names and the types of the reader boundary. · uses 1, used by 13

### Row 7

- [content folder `crates/model/catalog`](data-store/content-folder-crates~2fmodel~2fcatalog.md) · Content folder: files `3 .txt`. · uses 0, used by 1
- [content folder `crates/view/files`](data-store/content-folder-crates~2fview~2ffiles.md) · Content folder: files `35 .js, 11 .css, 1 .html`. · uses 0, used by 1
- [content folder `skill`](data-store/content-folder-skill.md) · Content folder: files `1 .md`. · uses 0, used by 1
- [R2 bucket `ikarita-shares`](data-store/r2-ikarita-shares.md) · R2 bucket: binding `SHARES`, bucket name `ikarita-shares`. · uses 0, used by 1
