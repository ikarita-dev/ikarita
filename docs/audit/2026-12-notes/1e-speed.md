---
type: Audit
title: "December 2026 audit, 1e: Speed tests and release map time"
description: "Results of the five speed tests and measurements of the full maps of their inputs for the release build of 0.1.0-alpha.16."
tags: [ikarita, audit, performance]
---

# The speed tests

The audit checks the five generated trees in `tests/speed.rs` on
`development` at `50d43b17`. D495 puts the tests in their own test
binary. Each test holds a lock from the start of the fixture setup
until the last check. D496 sets a limit of less than 15 seconds for
each `ikarita map --json --dry-run` command in the debug build.

See the [test rules](../../spec/16b-tests-release.md) and
[decisions D318, D387, D490, D495 and D496](../../decisions.md).

Run this command at the root of the repository.

```sh
cargo test --locked --test speed -- --nocapture
```

The audit ran the command once with Git 2.56.1 and once with Git 2.31.8.
All five tests passed in each run, with their existing checks. The
table gives the times that the test process wrote to standard error.
These times exclude the generation of the fixture and its commit.

| Test | Git 2.56.1 (s) | Git 2.31.8 (s) |
| --- | ---: | ---: |
| JavaScript | 0.474 | 0.490 |
| JavaScript with packages | 0.313 | 0.343 |
| JavaScript with addresses | 1.222 | 1.280 |
| Components | 0.783 | 0.672 |
| Ruby | 1.410 | 1.428 |

The longest time was 1.428 s, less than 10 percent of the limit. The
debug test of the components also checked that the map has 1,000
component parts. The debug test of the Ruby tree checked 1,000 Ruby
parts, 2,997 Rails routes, 666 views, 34 recurring tasks, 333 associations
and the web address of a service. All these checks passed.

# Release measurements

The second check uses the release binary and the method of
[1a](1a-cli.md). It measures the full `ikarita map` command on a fresh
local Git clone of each of the five trees. The command runs twice in
the same clone, for five pairs of runs per tree. The first command
writes the map. The repeat command runs with no change to the source.
For each pair use a new home folder, `CI=true` and the offline environment
of 1a. The time excludes the preparation and the checks of the files.

The binary is ikarita 0.1.0-alpha.16 from
`cargo build --release --locked` at `50d43b17`, with no release mark. Its
SHA-256 is
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.
The computer is the Linux x86-64 computer of 1a (Intel Core Ultra 5
226V, 8 logical CPUs, 15.1 GiB of RAM). The tools are Git 2.56.1 and
Python 3.13.18. The one-minute load average before the set of
measurements was 3.02. The file cache of the system was not cleared.

## Input trees

The audit used a Python translation of the paths and text of the
fixtures in `tests/speed/javascript.rs`, `tests/speed/components.rs`
and `tests/speed/ruby.rs`. It copied each file byte for byte from the
rules of the Rust tests, with the same file names, imports, constants
and filler text. The translation created each tree outside the
repository of ikarita, with a single commit, no remote and no installed
dependencies. The preparation checked the paths, file counts and byte
counts before the measurements.

The first three cases have 1,000 TypeScript files each.

- JavaScript has five imports of other files in each file.
- JavaScript with packages uses Stripe and reads an environment variable
  in each file.
- JavaScript with addresses has a Vite entry page, a constant address
  and two `fetch` calls per file, and 110 constant declarations per
  file as filler.
- Components has 334 Vue, 333 Svelte and 333 Astro files with a script
  and a template in each file. Each file imports the next file.
- Ruby has 334 models, 333 services and 333 controllers in nested
  modules. It includes the routes, recurring tasks and views of the
  speed test of Ruby release C (27d, D490). Each model has an
  association. Each service calls a web address.

The primary code files are the 1,000 files in `src/` or the 1,000 Ruby
files in the application folders. The total includes the configuration
files and, for Ruby, 666 view files.

| Tree | Primary files | Primary bytes | Range per file (bytes) | Total files | Total bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| JavaScript | 1,000 | 213,180 | 193–216 | 1,001 | 213,234 |
| JavaScript with packages | 1,000 | 148,060 | 140–149 | 1,001 | 148,120 |
| JavaScript with addresses | 1,000 | 5,480,730 | 5,467–5,482 | 1,002 | 5,480,834 |
| Components | 1,000 | 4,679,696 | 4,541–4,706 | 1,001 | 4,679,776 |
| Ruby | 1,000 | 3,887,561 | 3,839–3,929 | 1,670 | 3,921,239 |

The files of the Ruby speed test of 27d have approximately 3.9 KB per
primary file in the code of the audit base. The specification describes
a tree of 1,000 files of about 5 KB. The first two TypeScript cases have
smaller files. These measurements use the sizes that the tests generate.

## Results

All 50 commands gave exit 0. In each of the 25 pairs the repeat map had
the same file paths, bytes and modification times as the first map.
The number of map files and the sum of their lengths were the same
across the ten runs for each case.

The table gives the minimum, median and maximum of five measurements
per row. RSS (resident set size) has the meaning given in 1a. Linux
reports the largest RSS of the command or a waited descendant. The
value can include the RSS of the process before it starts the binary.

| Tree | Map | Time min/median/max (s) | RSS min/median/max (KiB) |
| --- | --- | --- | --- |
| JavaScript | First | 0.195 / 0.201 / 0.232 | 28,832 / 28,924 / 29,084 |
| JavaScript | Repeat | 0.152 / 0.169 / 0.183 | 29,180 / 29,472 / 29,572 |
| JavaScript with packages | First | 0.127 / 0.155 / 0.182 | 21,204 / 21,204 / 21,204 |
| JavaScript with packages | Repeat | 0.116 / 0.132 / 0.171 | 21,204 / 21,204 / 21,204 |
| JavaScript with addresses | First | 0.823 / 0.835 / 0.889 | 28,068 / 28,176 / 28,220 |
| JavaScript with addresses | Repeat | 0.809 / 0.831 / 0.851 | 28,648 / 28,736 / 29,056 |
| Components | First | 0.466 / 0.471 / 0.574 | 25,828 / 25,828 / 25,828 |
| Components | Repeat | 0.448 / 0.470 / 0.484 | 25,828 / 25,828 / 25,828 |
| Ruby | First | 1.079 / 1.093 / 1.121 | 39,184 / 39,284 / 39,316 |
| Ruby | Repeat | 1.076 / 1.088 / 1.124 | 38,036 / 38,264 / 38,324 |

| Tree | Map files | Map bytes |
| --- | ---: | ---: |
| JavaScript | 1,024 | 3,346,081 |
| JavaScript with packages | 1,025 | 1,739,566 |
| JavaScript with addresses | 1,025 | 1,798,518 |
| Components | 1,024 | 1,365,526 |
| Ruby | 1,121 | 6,484,953 |

The map counts include only regular files in `docs/ikarita/`.

# Assessment against the time goals

The debug tests provide evidence that D496 holds on this Linux
computer with both versions of Git.

The goal of [19a](../../spec/19a-js-reader.md),
[22d](../../spec/22d-addresses-view.md),
[25b](../../spec/25b-component-pages.md) and
[27d](../../spec/27d-ruby-examples.md) is at most 1 second for a full
`ikarita map` of 1,000 files of about 5 KB on the computer of the
measurements of 19a. All the release measurements of the four JavaScript
and component trees took less than one second on the audit computer.

Every release measurement of Ruby took more than one second, including
the repeat maps. The median of the first maps was 1.093 s on a tree with
3.888 MB of primary Ruby files. The measurements of 27d used a different
computer. For example, D490 gave a time of 0.69 s on an idle computer
and 0.93 s on a loaded computer with the requests of many files.
The new times are a reference for further tests of Ruby on this audit
computer. A comparison with the old times cannot establish a regression
because the computer and its load differ.

This item did not establish the change of time of the Rust and Go
readers of D318. This needs the before and after versions of the
address feature on the same inputs and computer.

No limit, test or product code changed in this item.
