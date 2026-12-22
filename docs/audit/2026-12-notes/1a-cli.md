---
type: Audit
title: "December 2026 audit, 1a: CLI speed and memory"
description: "The method to measure the CLI on real repositories, the first measurements on ikarita itself, and the speed limits of the tests."
tags: [ikarita, audit, performance]
---

# Method

Use the release profile of ikarita at commit `50d43b17` of `development`.
The input for the first measurement is this same commit of ikarita. In
1e, use the same method on the other apps. When a change to the code
needs a new measurement, use the same input commit and a new binary.

For each input, do these steps five times, one after the other.

1. Make a local clone of the input in a temporary folder outside all
   source repositories. Copy the git objects without hard links. Check
   out the specified commit and remove the remote. Do not install the
   dependencies or run the app.
2. If there is a map in the copy, remove `docs/ikarita/` from the
   working folder of the copy. The input commit and its index stay the
   same. Start with a separate, empty home folder and use `CI=true`.
3. Run `ikarita map`. This is the first write of the map. The command
   writes the map files to the copy. In CI, the command skips the hooks,
   merge setting, skill and block for agents (10b). A build with the
   release mark can write the CI job file at the first map. Use the
   offline settings for the language tools.
4. Count the regular files in `docs/ikarita/` and sum their lengths in
   bytes. Record the hash and modification time of each file.
5. Run `ikarita map` again in the same copy, with the same environment
   and without a change to the code. This run calculates the map and
   checks its files. When it finishes, compare the paths, hashes and
   modification times of the map files with those of the first run.
6. Keep the results and command logs outside the source repositories.
   Delete the copy and its temporary home folder.

Measure the time from just before the start of the command until it
ends, with a monotonic clock. The measure includes git, the language
tools, the parse children, the generation and comparison of the map
files, and the writes of the command. Write the command output to a
local log file. The time of the clone and the file checks after each
command is outside the measured time.

Use the Linux `wait4` system call to measure memory. Its `ru_maxrss`
value gives the maximum resident set size (RSS) in KiB, where one KiB
is 1 024 bytes. The value is the largest RSS of the command process or
of a descendant whose resource use passes back through the process
waits. A parser child that the command waits for can thus determine the
value. The measure does not give the sum of the RSS values of processes
that run at the same time.

Record one row for each command with its exit status, time, memory,
file count and size. Give the minimum, median and maximum times and
RSS for each of the two types of run. Count failed runs separately.
The measurement program accepts a binary, the app IDs and the number
of pairs of runs. It saves tables of the public apps separately from
those of the private apps. Their details stay in the private records
of the audit.

Run the measurements when no other audit build or benchmark runs.
The file cache of the system is not cleared. The first map has a new
copy of the files, and the repeat map can use the warm file cache. The
measures are for comparison on this computer.

# CLI speed tests and goals

- [D495 and D496](../../decisions.md) and [16b](../../spec/16b-tests-release.md):
  `tests/speed.rs` runs five generated cases of 1 000 code files. Each
  runs `ikarita map --json --dry-run` in the debug build, checks exit 0,
  and requires a time of less than 15 seconds on a CI runner. The speed
  tests have their own test binary and run in sequence under a lock.
  D496 records the longest CI test at 6.5 seconds on macOS x86-64.
- [19a](../../spec/19a-js-reader.md), [25b](../../spec/25b-component-pages.md)
  and [27a](../../spec/27a-ruby-reader.md) give the release goal (D318,
  D387) of a full `ikarita map` in at most 1 second for 1 000 files
  of about 5 KB, on the computer of the measurements of 19a. This goal
  applies to the generated JavaScript, component and Ruby trees. D318
  also limits the increase in time of the Rust and Go readers due to
  the address feature to 5 percent.
- [16b](../../spec/16b-tests-release.md) and
  `tests/commands/fleet.rs` set a separate limit for `example-fleet`.
  `ikarita map --dry-run`, including `cargo metadata`, must end in less
  than 5 seconds.

The measurements of real apps use the release build and write to disk.
They have different inputs from these tests. The 15 second limit is for
the generated tests, and the 1 second goal uses a specified input and
computer. The measurements in this item do not test those limits.

# First measurements

The binary came from `cargo build --release --locked` of the audit base,
without the release mark of [11c](../../spec/11c-freshness-ci.md).
`ikarita --version` gave `ikarita 0.1.0-alpha.16`. The binary uses the
release profile and the source-build rules of the tool. Its SHA-256 is
`18b9bd1b653eca69b6f3eff72846012c138a9c9257125a983035f4411e9478ea`.

The computer uses Linux x86-64, with an Intel Core Ultra 5 226V, 8
logical CPUs and 15.1 GiB of RAM. The tools for the runs were git 2.56.1,
cargo 1.100.1 and Python 3.13.18. The one-minute load average before the
first copy was 5.07. Other audit builds and benchmarks were paused.

All 10 commands gave exit 0. All the first runs wrote 454 new files. All
the repeat runs said that the map was current, with the same file paths,
bytes and modification times as the first run.

| Stage | Runs | Time min (s) | Time median (s) | Time max (s) | RSS min (KiB) | RSS median (KiB) | RSS max (KiB) | Map files | Map bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| First map | 5 | 0.741 | 0.827 | 1.197 | 23 052 | 23 656 | 25 168 | 454 | 1 179 086 |
| Repeat map | 5 | 0.629 | 0.662 | 0.718 | 22 856 | 23 648 | 24 768 | 454 | 1 179 086 |

The repeat map took less time than the first map in all five pairs of
runs. The median was approximately 20 percent less. The median RSS was
about 23 MiB for both types of run. The file counts and sizes include
Markdown pages and any other regular file in `docs/ikarita/` only.

The time varies with the computer load and the file cache. The results
give the first reference for comparisons with the same input. The
measurements of the other public and private apps belong to item 1e.
