---
type: Contributing Guide
title: Contribute to ikarita
description: "How to report what stopped you, how to build and test ikarita, and the rules for a change."
tags: [ikarita, contributing]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T00:29:16+09:00" }
---

# Contribute to ikarita

## Tell us what stopped you

This is the most useful help today. Open the form
[What stopped you?](https://github.com/ikarita-dev/ikarita/issues/new?template=what-stopped-you.yml)
Never put private code, a secret or the complete link of a shared map in a public issue.

To report a vulnerability, follow
[SECURITY.md](https://github.com/ikarita-dev/ikarita/blob/main/SECURITY.md).

## Before you change the code

ikarita helps a person understand their own app: the architecture now, what each part
does, what changed, and what a change impacts. A change that helps with none of these
questions does not go in. For a new feature, open an issue first.

1. Read [docs/spec](https://github.com/ikarita-dev/ikarita/tree/main/docs/spec), and
   change the spec with the code.
2. Read `docs/ikarita/README.md`, the map of this repository, then the page of each part
   that you change.
3. Start your branch from `development`, and open the pull request to `development`.

A reader of a new language is one new crate with its example repositories.

## Build and test

```sh
cargo build
cargo xtask ci     # the steps of the jobs lint and test of the CI
```

The tests need `cargo`, `go` and `git`. The tests of the share service and of the page
also need Node.js (the version of `.node-version`); the CI job file
`.github/workflows/ci.yml` gives their commands.

## Your commit

- Say in the body what was wrong or missing for the user, in plain words.
- Commit `docs/ikarita/` with your change. The git hooks write it; do not edit it by hand.
- Put no private fact in a file: no local path, no e-mail, no code of a private project.

Your contribution gets the two licences of ikarita, as the
[README](https://github.com/ikarita-dev/ikarita/blob/main/README.md#licence) says.
