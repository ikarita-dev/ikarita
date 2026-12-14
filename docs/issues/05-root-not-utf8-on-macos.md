---
type: Issue
title: "The error root-not-utf8 has no test on macOS"
description: "The test of a repository root whose name is not UTF-8 runs only on Linux. Closed with no work: macOS refuses such a name, and the code is the same on each system."
x-ikarita-issue-status: closed
x-ikarita-milestone: "M1"
tags: [ikarita, issue, m1, commands, tests]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-14T21:03:51+09:00" }
---

A leftover of the second verification of the audit of milestone M1.
**Closed on 2026-12-14 with no work.** It is kept here so that nobody
opens it again.

## What it was

When the root folder of the repository has a name that is not UTF-8, the
tool stops with the error `root-not-utf8`. The test of this
(`tests/commands/root_not_utf8.rs`) is compiled only on Linux, so the
macOS jobs of CI do not run it.

## Why it is closed

- macOS refuses to make such a folder. Tested on 2026-12-14 on an APFS
  disk: the system call gives error 92, "Illegal byte sequence". So the
  test cannot run there.
- The code that gives the error is not specific to a system. The Linux
  jobs of CI (`ubuntu-24.04` and `ubuntu-24.04-arm`) run the test and
  pass.

One case stays without a test: a disk on macOS that is not APFS and that
accepts such names (for example a network disk). The same code runs
there.

## Related

- [The commands: tests](/spec/10e-commands-tests.md)
- [Audit of milestone M1](/audit/2026-12-13-m1-audit.md)
