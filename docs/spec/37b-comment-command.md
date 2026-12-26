---
type: Spec
title: "ikarita spec 37b — the command `ikarita comment`"
description: "ikarita comment prints the text of a pull request comment and sends nothing. The options and the help, the commit that it compares with, how each number is made, what the text can miss, the JSON and the tests."
tags: [ikarita, spec, change, pull-request, commands]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-27T01:28:50+09:00" }
---

[37a](/spec/37a-pull-request-comment.md) says what the person reads. This file has the command
that makes the text. It reads the working folder, prints Markdown on the standard output, uses no
network and writes no file (D1048).

# The help

```text
Print the comment of a pull request: what changed, and the URLs to check.

Usage: ikarita comment [--since <revision>] [--short] [--json]

Reads the working folder of this git repository, also the changes that
are not committed, and compares it with the commit before the change.
Prints Markdown on standard output. It sends nothing and writes no file:
your CI job posts the text. Each word comes from the code or from the
descriptions of the map; no LLM writes it. When the change touches no
part of the app (only tests or documents), it prints nothing.

Options:
  --since <revision>  Compare with the commit where your work left this
                      branch (default: the first parent of HEAD, which is
                      the base in the CI job of a pull request)
  --short             Leave out the closed lists, for a host that does not
                      show <details>; their numbers stay
  --json              Print the same facts as one JSON document
  -h, --help          Show this help

Exit codes: 0 the text is printed or there is nothing to say, 2 an error.

Examples:
  ikarita comment --since origin/main
  ikarita comment > comment.md
  ikarita comment --json
```

# The commit to compare with

**(D1055)**

- With no `--since`: the first parent of `HEAD`. In the CI job of a pull request `HEAD` is the
  merge, and its first parent is the branch that gets the change. The last line then names the
  second parent: the head of the pull request, which a person knows.
- With `--since main`: the commit where the work left `main` (`git merge-base`). A shallow clone
  can have no common commit; then it is `main` itself.
- The changes that are not committed count, and the last line says it.
- No commit before `HEAD`: the error `nothing-to-compare`, exit 2.

A change of only tests, documents, manifests or lock files prints nothing on the standard output,
the note `no-comment` on standard error, and exits 0.

# How each number is made

- **A URL** is an App and a path. `GET /books` and `POST /books` are one URL. The names of the
  parameters do not count when the two points are compared (36b).
- **The changed part** is the smallest part that holds the changed file. The row has the path of
  the file, or the folder when more files of the part changed. A changed file with no
  part is a row only when a request uses it.
- **The URLs of a part** use at least one of its changed files (33b). For a removed file, they are the
  URLs of before that are still there.
- **A file that only lists URLs** (D1043): a URL has its route there, and no request runs its
  code. Its cell says `lists URLs`.
- **All URLs** are the ones of the Apps with a URL in the lists. With more than one App, each URL has the
  name of its App.
- **`run the changed code`** (D1054): the code of a function on the way is different, with no
  comments. Each function of a changed file counts, also one that uses no table and no service.
  This needs an App whose ways the map compares: Axum, Laravel and CakePHP. The other URLs that use
  the file are in a closed list: a constant, a type or a template can have changed for them.
- **`Perhaps`**: the code does not say for sure that the URL uses the change (D956).

# The JSON

`--json` prints one object `comment`. `text` is the Markdown, or null with no comment.

| Key | What |
| --- | --- |
| `base`, `commit`, `uncommitted` | the two commits, and if the folder has changes that are not committed |
| `parts` | `part`, `path`, `change` (`new`, `changed`, `removed`), `description`, `listsUrls`, `urls` |
| `urls.known` | `yes`, `no` (a framework or a library that is not read) or `none-found` |
| `urls.runChangedCode` | true when each URL of `check` runs a changed function |
| `urls.check`, `otherUsers`, `perhaps` | lists of `app` and `path`, in the order of the text, complete |
| `urls.total`, `new`, `noLongerFound` | the number of all URLs, and the lists with `methods` |
| `different` | `urls`, `new`, `noLonger`: the tables, services and pages of 36b |
| `notRead`, `unread` | the routes and the files that the map could not read |

# What the text can miss

- A rule outside a function (a constant, a type, a template) is no "changed code"; the URL is in the
  list of the ones that use the file.
- A changed migration, a job and a layer around the code are not named.
- The two maps are made each time: 1 to 4 seconds for the five examples of 37a on a laptop.

# The tests

- `src/comment/tests.rs`: each first sentence, the limits (6, 7, 8, 400 parts and 5 000 URLs), and a
  Markdown reader that finds no HTML, no link and no call to a person that the repository made.
- `src/comment/escape.rs`: each kind of sign. The tests were seen to fail with no escaping.
- `crates/core/src/touched/tests.rs`: a helper that uses nothing, a file that only lists URLs, another
  name of a parameter, a removed file, a page that no reader follows.
- `tests/commands/comment.rs`: the binary in a repository with a pull request: the merge, a branch,
  `--json`, `--short`, a hostile file name, no change, and no commit before `HEAD`.

# Related

- [37a — a comment in the pull request](/spec/37a-pull-request-comment.md)
- [36b — what an address does now](/spec/36b-address-before-after.md)
- [10a — the commands](/spec/10a-commands.md)
