---
type: Audit
title: "December 2026 audit, 1e: Cost of the Ruby map"
description: "A second measurement of the Ruby speed tree, with files of about 5 KB, separate CPU times and samples of the parse child."
tags: [ikarita, audit, performance, ruby]
---

# Question

In [1e-speed](1e-speed.md) the median time of the full release map of
1,000 Ruby files was 1.093 s. [27a](../../spec/27a-ruby-reader.md) and
[27d](../../spec/27d-ruby-examples.md) have a goal of at most 1 s for
1,000 files of 5 KB on the computer of the measurements of
[19a](../../spec/19a-js-reader.md). The current test generates files of
approximately 3.9 KB. This item looks for work that the reader does more
than once and that could explain the time.

# Second set of full maps

The measurements use the same computer, release binary of `50d43b17`
and isolated Git clones as 1e-speed. The SHA-256 of the binary is
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.
The one-minute load average before these measurements was 4.04. The file
cache of the system was not cleared. Each set of three pairs ran in the
order exact, 5 KB, 100 additional gems. Five sets ran, one command at a
time. Each pair used a fresh clone and a fresh home folder, with the
offline environment of [1e-cli](1e-cli.md).

The three trees have the same routes, models, controllers, services,
views and tasks. Make the following changes to the exact input of
`tests/speed/ruby.rs`, outside the repository of ikarita.

- Exact. Use the same inputs as 1e-speed, with the same paths and bytes.
- 5 KB. Add methods `step60` to `step77` after `step59` in each of the
  1,000 primary Ruby files. Use the existing method template, including
  its two line ends after `end`. No configuration or view file changes.
- 100 additional gems. Add 100 lines to the Gemfile of the exact tree,
  `gem "audit_gem_000"` to `gem "audit_gem_099"`, each with a line end.
  These are synthetic names. No gems are installed.

The generator checks the lengths and bytes of all the tracked files.
The input digest is SHA-256 over each path, a zero byte, the file bytes
and a zero byte, in path order. The digest of the exact tree is identical
to that of the previous measurement.

| Tree | Primary files | Primary bytes | Min–max bytes per file | Total files | Total bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Exact | 1,000 | 3,887,561 | 3,839–3,929 | 1,670 | 3,921,239 |
| 5 KB | 1,000 | 5,003,561 | 4,955–5,045 | 1,670 | 5,037,239 |
| 100 additional gems | 1,000 | 3,887,561 | 3,839–3,929 | 1,670 | 3,923,239 |

All 30 commands gave exit 0. Each of the 15 repeat maps had the same
file paths, contents and modification times as its first map. All 30
maps had 1,121 files and 6,484,953 bytes in `docs/ikarita/`. They also
had the same digest, SHA-256 over the relative paths in order, each
followed by a zero byte and its 32-byte SHA-256 file digest.

`3d1dfe572a691913ec24949cc7e2c84329f2dc1ca46e4bf2c78ca6252839466e`

| Tree | Map | Wall time min/median/max (s) | Peak RSS median (KiB) |
| --- | --- | --- | ---: |
| Exact | First | 1.063 / 1.095 / 1.109 | 39,444 |
| Exact | Repeat | 1.030 / 1.060 / 1.100 | 38,056 |
| 5 KB | First | 1.304 / 1.341 / 1.351 | 41,768 |
| 5 KB | Repeat | 1.286 / 1.295 / 1.331 | 40,548 |
| 100 additional gems | First | 1.066 / 1.078 / 1.129 | 39,356 |
| 100 additional gems | Repeat | 1.048 / 1.059 / 1.108 | 38,000 |

For each whole command, the harness waits for exit with `waitid` and
`WNOWAIT` before it reads the final Linux `/proc/<pid>/stat` entry of
its own process. This gives the user and system CPU time of the map
process and of the children for which it waited, at a resolution of
0.01 s. It then reaps the process with `wait4`, which gives the total
CPU time and peak RSS as in 1e-cli. Preparation and map checks are
outside the measured times. The children include Git commands and the
Ruby parse child.

| Tree | Map | Parent user/system CPU median (s) | Waited descendants user/system CPU median (s) |
| --- | --- | --- | --- |
| Exact | First | 0.08 / 0.05 | 0.89 / 0.01 |
| Exact | Repeat | 0.08 / 0.05 | 0.88 / 0.01 |
| 5 KB | First | 0.08 / 0.06 | 1.14 / 0.01 |
| 5 KB | Repeat | 0.08 / 0.05 | 1.13 / 0.01 |
| 100 additional gems | First | 0.10 / 0.06 | 0.88 / 0.01 |
| 100 additional gems | Repeat | 0.10 / 0.05 | 0.88 / 0.01 |

The first maps of the 5 KB tree took 0.246 s more at the median than the
exact tree. Almost all the extra CPU time was in the children. The
additional gems gave a 0.02 s increase in the median user CPU time of
the parent. The ranges of whole-map wall times overlap those of the
exact tree.

# CPU profile of the parse child

The release binary has no symbols. The audit uses a separate replay of
the child protocol described in [03e](../../spec/03e-command-runner.md)
to measure release child CPU time and get symbols from the existing
debug binary. The latter has optimization level 3 for tree-sitter, its
Ruby grammar and the Ruby reader, as set in `Cargo.toml`. Its other
crates use their debug profiles. Its SHA-256 is
`e21a5479b5fbe17e8560452ed4b2835a8bfb12176fc6f37681f2193135abbe2c`.

For each of the exact and 5 KB trees, the harness models the requests of
the Ruby reader. It sends the Gemfile and the application configuration
first, then the 1,000 primary code files in path order, then the routes
as DSL, the routes as code for service facts, and the recurring schedule
as YAML. It uses the same count and byte limits of D490 (64 files and
250,000 bytes per batch). It starts a new child when the previous reply
has the `.` marker. The executable serves the real child protocol, with
all its parser limits. After the last request the harness closes the
input and waits for exit. CPU time comes from `wait4` for each child.

The modeled primary-file batches number 16 for the exact tree and 21
for the 5 KB tree. Five other requests bring each total to 21 and 26.
D490 describes 20 primary-file batches for 1,000 files of 5,000 bytes.
The difference comes from the actual sizes of the files and the
250,000-byte limit. These counts come from the replay. The audit did
not trace the requests of the full CLI command.

| Tree | Child | Files | Requests | Release user CPU (s) | Release system CPU (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Exact | 1 | 768 | 14 | 0.645 | 0.005 |
| Exact | 2 | 237 | 7 | 0.230 | 0.006 |
| 5 KB | 1 | 597 | 14 | 0.622 | 0.007 |
| 5 KB | 2 | 408 | 12 | 0.485 | 0.005 |

The release replay total user CPU time is 0.875 s for the exact tree
and 1.107 s for the 5 KB tree. These values are close to the waited
descendant median user CPU times of the full maps. This was one separate
replay of each tree.

The audit then records samples of each of these four request streams
with the debug child, using `gprofng collect app -p hi -F off -a off`.
It checks the full replies of each profiled child against the bytes of
the equivalent release child's replies. They were identical. It reads
the 40 functions with the most exclusive total CPU time with
`gprofng display text -limit 40 -functions`. The table gives the CPU
time of each profile and the inclusive time of `ts_parser_parse`,
which includes the functions that it calls.

| Tree | Debug child | Sampled CPU (s) | Parser inclusive CPU (s) | Parser share |
| --- | ---: | ---: | ---: | ---: |
| Exact | 1 | 0.699 | 0.488 | 69.76% |
| Exact | 2 | 0.260 | 0.170 | 65.52% |
| 5 KB | 1 | 0.685 | 0.501 | 73.22% |
| 5 KB | 2 | 0.531 | 0.346 | 65.10% |

The largest exclusive CPU time in each of the four profiles was
`ts_lex`, of the Ruby grammar. It had between 15.3% and 18.1% of the
total sampled CPU time. The profiles show that most CPU time in the
child goes to making the syntax tree. The profiles are evidence of
where the work is in the child. The measured percentages are for the
existing debug build, and the whole-map times are for the release
build.

# Repeated work and decision

The audit examined three specific costs in the reader.

- In `crates/reader-ruby/src/parse/walk.rs`, each visited node gets
  `cursor.field_name()` at the call of `Walk::node`. That method uses the
  field name only for a node whose parent is a `class`, `module`,
  `assignment` or `operator_assignment`. The other calls of this tree
  cursor method are unnecessary. The existing parent-kind stack permits
  the reader to skip those calls with the same traversal and facts.
  The profile samples of `ts_tree_cursor_current_field_id` total about
  0.010 s for the exact tree, about 1% of its sampled CPU time. In the
  larger tree the function has 0.006 s in the first child and is below
  the display limit of 40 functions in the second. The samples show a
  small cost. They do not establish a material gain from a change.
- In `crates/reader-ruby/src/services.rs`, the reader makes the set of
  gem names of the App for each owned Ruby file. This set is constant
  for each App, so the reader could make it one time per App. The extra
  100 names in the third tree increase this work. The median increase
  of parent user CPU time is 0.02 s and the difference of whole-map
  wall time is within the range of the measurements. These names do
  not establish a material delay in this sample.
- `crates/reader-ruby/src/parse/address.rs` makes a second walk of the
  syntax tree when the text contains `://`. This walk collects bindings,
  strings and calls to resolve a service address. The 5 KB tree has no
  new addresses. In its second child the function `addresses` has
  0.048 s inclusive sampled CPU time (9.01%). This walk has its own rules
  for scopes and for the nodes it visits. The measured time includes
  necessary work. The audit did not prove a change that removes that
  work with the same service facts and limits.

The audit recommends no performance change from this item. The
possible small reductions of field-name lookups and repeated gem-name
sets do not explain the observed times. A large change to the parser
or its address walk needs separate evidence and tests of coverage and
limits. Every repeat map in this item was unchanged. In 1e-speed the
debug tests of D496 passed on both versions of Git. The 1 s goal of
27a and 27d refers to another computer, so the times here alone cannot
establish a regression or a CI failure.

No product code, tests or limits changed in this item.
