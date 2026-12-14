---
type: Issue
title: "A very large flat function is refused"
description: "The guard of the Rust reader refuses a file with about 20,000 match arms, 20,000 functions inside one function or 6,666 else-if branches, although it is not deeply nested. Decide before the release (milestone M5): fix or accept."
x-ikarita-issue-status: open
x-ikarita-milestone: "M5"
tags: [ikarita, issue, m5, rust-reader, guard]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-14T21:03:51+09:00" }
---

A leftover of the second verification of the audit of milestone M1.
**Decide before step 21, [the release](/build/tickets/21-release.md):
fix it, or accept it and write it as a known limit.**

## What happens

Before the parse, the guard of the Rust reader counts tokens that can
make the parser go deeper, and refuses a file when the count passes
20,000 (`DEPTH` in `crates/reader-rust/src/guard.rs`). The count goes
back to 0 only at the end of an item at an item level (the file, or the
body of `impl`, `trait`, `mod` or `extern`). Inside the body of one
function it never goes back.

So a function that is long but not deep is refused. Measured on
2026-12-14:

| Form inside one function | Largest number that is accepted |
| --- | --- |
| Arms of one `match` | 19,994 |
| Functions inside the function | 19,998 |
| Branches `else if` | 6,666 |

A flat file is not affected: a file with 60,000 items at the item level
is accepted.

The tool does not give a wrong result. The file gets the entry "files
too large or too deeply nested to read" in the map, and the other files
are mapped. Code that people write does not reach these numbers; code
that a program generates (a large table as one `match`) can.

## Why it is not a small fix

The guard exists because the parser has no limit of depth: a file that
is too deep makes a stack overflow, which stops the whole tool. The
first try to make the count go back at more places opened a hole: a
file that the guard accepted made a stack overflow. The rule is safe
only when the differential test proves, for each form, that the count
times 4 is at least the real depth
(`crates/reader-rust/src/guard/differential.rs`).

## Options

1. **Accept.** Write the limit in the README and in
   [the Rust reader](/spec/04a-rust-reader.md). No risk.
2. **Fix.** Let the count go back at the end of a statement or of a
   `match` arm inside a block. Each new rule needs its proof in the
   differential test, with the long run.
3. **Wait for the child process.** When
   [the parse runs in a child process](/issues/01-parse-in-a-child-process.md),
   a stack overflow stops only the child. The guard can then be less
   strict, and this issue becomes small.

## Related

- [The parse in a child process (D156)](/issues/01-parse-in-a-child-process.md)
- [The Rust reader: crates and modules](/spec/04b-rust-modules.md)
- [Audit of milestone M1](/audit/2026-12-13-m1-audit.md)
