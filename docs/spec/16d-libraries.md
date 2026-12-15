---
type: Spec
title: "ikarita v0 spec — the repository of ikarita: the libraries"
description: "Specifies the libraries of the tool and of the share service, the licences that deny.toml allows, the content of deny.toml, and the rule for a new library."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:14:04+09:00" }
---

This file is the fourth of four files on the repository of ikarita. It
specifies the libraries that the tool and the share service use, the
licences that the repository allows, and the file `deny.toml`.

The crates of ikarita are in
[The repository of ikarita](/spec/16a-repository.md). The job of CI that
runs `cargo deny` is in
[The tests and the release](/spec/16b-tests-release.md).

# The allowed licences

The repository allows exactly these licences, for each library of the
tool, of the readers and of the service:

`MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`,
`Unicode-3.0`, `Unicode-DFS-2016`.

[The reader boundary](/spec/03a-reader-boundary.md) gives the same list
for a library of a reader. An expression with `OR` is allowed when one
of its licences is in the list; an expression with `AND` is allowed when
each of its licences is in the list.

# deny.toml

`deny.toml` at the root of the repository has these rules:

- `[licenses] allow` is exactly the list of "The allowed licences".
  Each other licence fails.
- `[sources]`: only the registry crates.io; no git source and no other
  registry (`unknown-registry = "deny"`, `unknown-git = "deny"`).
- `[advisories]`: each library with an advisory of the RustSec database
  fails: a security advisory, an unmaintained crate or an unsound crate
  (the defaults of `cargo deny`). A yanked version is a warning.
- The check covers each crate of the workspace, also the service and
  `xtask`. Because the root `Cargo.toml` is also a package, CI runs
  `cargo deny --workspace check`; without `--workspace`, the check covers
  only the package `ikarita` and its libraries.

# The libraries

The libraries of the tool and of the service. Each has a licence of the
list of "The allowed licences". The
licence of the version in `Cargo.lock` counts.

| Library | Crate of ikarita | Work | Licence |
| --- | --- | --- | --- |
| `serde`, `serde_json` | model, readers, ikarita, service | the JSON of `cargo`, `go`, the map data, the cache, the record, the messages of the parse child (`03e`; the Rust reader turns on the feature `unbounded_depth` of `serde_json`, because the guard bounds the depth) | `MIT OR Apache-2.0` |
| `syn`, `proc-macro2` | reader-rust | Rust files | `MIT OR Apache-2.0` |
| `toml_edit` | reader-rust, reader-wrangler | TOML with the line of each key | `MIT OR Apache-2.0` |
| `tree-sitter` 0.26 (with `tree-sitter-language` 0.1.7), `tree-sitter-go` 0.25 | reader-go | Go files; 0.27 of `tree-sitter` and 0.1.8 of `tree-sitter-language` need Rust 1.90, and the minimum is 1.89 (`16a`) | `MIT` |
| `sha2` | core, share, view, service | the hash of a file, a page name, the delete token, the hashes of the content policy of the local page (`12g`) | `MIT OR Apache-2.0` |
| `flate2` 1.1 (back end `miniz_oxide`) | share (`lock`) | raw DEFLATE | `MIT OR Apache-2.0` |
| `aes-gcm` 0.11 (features `aes`, `alloc` only) | share (`lock`) | AES-256-GCM | `Apache-2.0 OR MIT` |
| `getrandom` | share, ikarita, service (`wasm_js`) | the key, the nonce, the token, the identifier, temporary names | `MIT OR Apache-2.0` |
| `base64` 0.23 | share (`lock`; later also without it), service | base64url | `MIT OR Apache-2.0` |
| `ureq`, `rustls` (provider `ring`), `rustls-platform-verifier` | ikarita | the HTTP client of `share` and `unshare` | see `14c` |
| `rustix` (features `process`, `event`, `fs`) | exec | the process group of a run and its kill (`03e`); `poll` on the pipes, so that no thread waits after a run; the read of a small regular file with no follow and no wait (a toolchain file, a `SKILL.md` of `15`); the memory limit of the parse child on Linux (`setrlimit`, `03e`) | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` |
| `signal-hook` | ikarita | the cleanup on `SIGINT`, `SIGTERM` and `SIGHUP` | `MIT OR Apache-2.0` |
| `yaml-rust2` | ikarita | the header of a `SKILL.md` that is there (`15`), with its event parser | `MIT OR Apache-2.0` |
| `worker`, `worker-build` | service | the Worker | `Apache-2.0` |

- The Wrangler reader parses JSON and JSONC with its own code (comments
  and trailing commas only, the last of two equal keys wins, the line of
  each key and value, no recursion, a depth limit of 1 000, files of at
  most 10 MB; see `06a`), not with a library.
- The tool parses its arguments with its own code, because the help texts
  and the usage errors of `10a` are exact. It formats a date with its own
  code. It has no other library.
- **A new library** needs a licence of the allowed list, a reason that the
  code of ikarita cannot meet in a small file, and a line in this table.
  `cargo deny --workspace check` in CI refuses each other licence, each
  source that is not crates.io, and each library with an advisory
  ([The tests and the release](/spec/16b-tests-release.md)). A licence
  that is not in the list needs a decision of the owner.
- **No library inside the page** (D91). The view has no outside script,
  no outside style and no package of npm. The Node.js packages of the
  repository (`wrangler`, Playwright) are tools of the tests and of the
  deployment; they are never in a page or in the binary.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D63, D65 | The allowed licences |
| D91 | The libraries (no library inside the page) |

# Related

- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Sharing: the commands](/spec/14c-share-commands.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
