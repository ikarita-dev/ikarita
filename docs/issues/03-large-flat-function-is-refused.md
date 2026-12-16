---
type: Issue
title: "A very large flat function is refused"
description: "The guard of the Rust reader refuses a file with one long function that is not deeply nested, when its arms or items hold tokens that count and have no comma or semicolon: about 20,000 arms 1 | 7 => { x }, or about 6,660 else-if branches. Plain match arms are read. Accepted as a known limit (D165, option 1). Closed on 2026-12-16."
x-ikarita-issue-status: closed
x-ikarita-milestone: "M5"
tags: [ikarita, issue, m5, rust-reader, guard]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-16T10:01:48+09:00" }
---

A leftover of the second verification of the audit of milestone M1.
**Closed on 2026-12-16 by D165** of [the decisions](/decisions.md),
before step 21, [the release](/build/tickets/21-release.md). It is kept
here so that nobody opens it again.

## How it is settled

Option 1: **accept** it as a known limit. The README names it in "Known
limits", and [the Rust reader](/spec/04a-rust-reader.md) in "Known
limit: one very large function". The parse child (D163,
[ticket 22](/build/tickets/22-parse-in-a-child-process.md)) does not
make a weaker guard safe by itself: the depth of a stack overflow
differs between builds and versions of `syn`, so the map would differ
between computers, and each such file would cost a crash of a child, a
second try and two new children.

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

**Correction (2026-12-16, audit before the release).** The text above
is too wide. The count also goes back at a `;`, and at a `,` when no
mark of the guard is open; only the tokens that can make the parser go
deeper add to it (`|`, `if`, `as`, `return`, the operators, ...). So
only arms or items that hold such tokens and have no `,` or `;` reach
the limit. The numbers above were of such forms: arms with one counting
token each (for example `1 | 7 => { x }` or `-1 => { x }`: 19,994), and
items with a return type (`fn g1() -> i32 { 1 }`: 19,996 to 19,998,
by the code around them). Measured with the release build:

| Code inside one function | Largest number read |
| --- | --- |
| Arms `1 => 2,`, `1 => { x }` or `"a1" => { x }` | over 100,000 |
| Arms with a `,`: `1 \| 7 => 2,` or `y if y == 1 => 2,` | over 100,000 |
| Items `fn g1() {}` or `const C1: i32 = 1;`, statements `let a1 = x + 1;` | over 100,000 |
| Arms `1 \| 7 => { x }` or `-1 => { x }` | 19,994 |
| Items `fn g1() -> i32 { 1 }` | 19,996 |
| Arms `y if y == 1 => { x }` or `1..=2 => { x }` | 6,664 |
| Branches `else if x == 1 { }` | 6,664 |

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
