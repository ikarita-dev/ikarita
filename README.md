---
type: Readme
title: ikarita
description: "ikarita: the map of your code. A command-line tool that writes an always-current map of the architecture of one Rust or Go repository into the repository, and checks in CI that the map is current. Alpha: map and check work."
tags: [ikarita, readme]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T12:41:10+09:00" }
---

# ikarita

**ikarita: the map of your code.** "Ikarita" is the Kinyarwanda word for
"map".

Agents write code faster than a person can read it. ikarita reads one Rust
or Go repository and writes a map of its architecture into the repository,
in `docs/ikarita/`: one markdown page for each part, with its description,
its files and its relations to the other parts. The map is made from the
code, so it is always current. CI checks that the committed map is the map
of the code.

## Status

**Alpha.** The commands `map` and `check` work. The git hooks, the
interactive page and sharing come later.

## Install

```sh
cargo install ikarita --locked --version 0.1.0-alpha.1
```

ikarita needs git 2.31 or later. For a Rust repository it needs `cargo`;
for a Go repository it needs `go`.

## Use

Run the commands inside a git repository:

```sh
ikarita map                     # write the map to docs/ikarita/
ikarita map --dry-run           # see which pages would change; write nothing
ikarita map --json --dry-run    # the map data as JSON, for an agent
ikarita check                   # exit 1 when docs/ikarita/ is not current
```

Commit `docs/ikarita/` with the code. Do not edit it by hand. In CI, run
`ikarita check`: it fails when the map is not the map of the code. Run
`ikarita --help` and `ikarita <command> --help` for each option.

## Known limits

This alpha has these known limits:

- On macOS, a hostile repository can make ikarita use some gigabytes of
  memory.
- A hostile Rust file with very many different paths makes the memory of
  the Rust reader grow with the size of the file.
- The Rust reader refuses a file with a very large flat function (for
  example about 20 000 match arms), although the function is not deeply
  nested.
- On a disk that ignores letter case, a submodule at `Docs` that is not
  checked out does not stop `ikarita map`: ikarita writes into its folder.

Each limit is an open issue in
[docs/issues](https://github.com/ikarita-dev/ikarita/tree/main/docs/issues).

A build from source (a clone, `cargo install --path` or `--git`) is not
a release: crates.io can lack its version. So it writes no CI job file
and never raises the version of a map, and a new map gets its version
with `+source` (for example `0.1.0-alpha.2+source`). The first release
build from crates.io that runs on that map gives it its own version and
writes the CI job file. A map that a build from source made with a newer
version than this alpha still needs that build until the version is
published, because this alpha does not write over it.

## The spec

The design record and the spec of ikarita v0 are in the repository:
[docs/spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec).

## Licence

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

The map that ikarita makes of your repository belongs to you. The licence of
ikarita does not apply to it.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
