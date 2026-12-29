---
type: Spec
title: "ikarita spec 37b — the command `ikarita comment`"
description: "ikarita comment prints the text of a pull request comment, and with --link it makes the shared map that the text links to; ikarita comment --on writes the CI job file that posts it on GitHub. The options and the help, the commit that it compares with, how each number is made, what the text can miss, the JSON, the job, what a hostile pull request can still do, and the tests."
tags: [ikarita, spec, change, pull-request, commands]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-29T14:57:28+09:00" }
---

[37a](/spec/37a-pull-request-comment.md) says what the person reads. This file has the command
that makes the text. It reads the working folder, prints Markdown on the standard output, and writes
no file. It uses the network only with `--link` (D1048, D1122). With `--on` it writes only the CI job file of GitHub.

# The help

```text
Print the comment of a pull request: what changed, and the URLs to check.

Usage: ikarita comment [--since <revision>] [--short] [--link] [--json]
       ikarita comment --on [--link] [--json]

Reads the working folder of this git repository, also the changes that
are not committed, and compares it with the commit before the change.
Prints Markdown on standard output. It writes no file, and it sends
nothing without --link: a CI job posts the text. ikarita uses no LLM for it: each word comes
from the code or from the descriptions that you or your agent wrote.
When the change touches no part of the app (only tests or documents), it
prints nothing.

Options:
  --since <revision>  Compare with the commit where your work left this
                      branch (default: the first parent of HEAD, which is
                      the base in the CI job of a pull request)
  --short             Leave out the closed lists, for a host that does not
                      show <details>; their numbers stay
  --link              Put a link to the map in the text. This sends a locked
                      map to ikarita.dev, which cannot read it: the key is
                      only in the link. Each person who can read the pull
                      request can open the map. In a public repository, this
                      is everybody. The link works for 7 days. When no link
                      can be made, the text has the command that opens the
                      map, as without --link
  --service <address> With --link: send to your own share service (default:
                      https://ikarita.dev, or IKARITA_SHARE_SERVICE)
  --on                Write .github/workflows/ikarita-comment.yml: from the
                      next commit, GitHub Actions keeps one comment in each
                      pull request, updated at each push. Another host has
                      no such file: its job can post what this prints. With
                      --link, each push also makes a link to the map; run it
                      again without --link to turn only the link off
  --json              Print the same facts as one JSON document
  -h, --help          Show this help

Exit codes: 0 the text is printed or there is nothing to say, 2 an error.

Examples:
  ikarita comment --since origin/main
  ikarita comment > comment.md
  ikarita comment --on
  ikarita comment --on --link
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
- **All URLs** are the ones of the Apps with a URL in the lists. This is the number of the App, and not
  of one box of the picture, which has only the URLs of its own files (D1071). With more than one App, each URL has the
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
| `map` | `link` and `expires` of the shared map, or null; `command`, the command that opens the map. All is null with no comment |
| `notRead`, `unread` | the routes and the files that the map could not read |

# The CI job file

**(D1047, D1056)** `ikarita comment --on` writes `.github/workflows/ikarita-comment.yml`. The person
commits it, and deletes it to turn the comment off. The exact text is in
`src/setup/comment_job.rs` and its two scripts.

- **(D1121)** `--on` writes the form with no link, and `--on --link` the form with the link. A file
  that is the other form, for any service, gets the new form. A file with another text stays: the error
  `comment-job-exists`. A build from source writes none
  (`comment-job-not-release`), because crates.io can lack its version.
- A raise of the version of the map changes the line `IKARITA_VERSION`, as in the file of the check
  ([11c](/spec/11c-freshness-ci.md)).
- The event is `pull_request`, never `pull_request_target`. When a person changes the event, no job
  runs.

| Job | Rights of its token | What it does |
| --- | --- | --- |
| `read` | `contents: read` | Installs ikarita from crates.io, **then** gets the merge of the pull request (2 commits, no token in the clone), makes the text, puts it in the summary and in an artifact |
| `post` | `pull-requests: write` | Gets the artifact and writes the comment. It has no checkout, no ikarita and no program of the repository |

The two jobs are on two computers. The token that writes is only in the last step of `post`. That step
gives it to `curl` on standard input. Each value of the pull request goes in by the environment, and
no `${{ }}` is in a script. The only actions are the ones of GitHub, pinned by their commit.

## The link

The form with the link has three more things in the job `read`, and nothing else is different:

- `LINK` is `yes` only when the branch of the pull request is in the same repository. The step then
  runs `ikarita comment --link`.
- `IKARITA_SHARE_SERVICE`, only for a service that is not ikarita.dev (`--service`, or this
  variable when `--on --link` runs). The address is checked as in [14a](/spec/14a-sharing.md), so it has
  only letters, digits, `.`, `-`, `:` and `[]`.
- When there is a warning, for example `no-link`, it goes into the summary of the job, below the text.

What must stay true:

| | |
| --- | --- |
| **The log** | The link with its key is never in the log of a job: a log can be sent to other systems. The text goes to a file, the summary and the artifact of one day. Each of these three is open to the same persons as the pull request |
| **A fork** | No link: the job of a stranger sends nothing to the service. The text in the summary has the command |
| **A hostile branch name** | Only the name of the base branch is used, from `GITHUB_BASE_REF`, and only with letters, digits, `.`, `_`, `-` and `/`, and no `-` at the start |
| **Hostile code** | The names of the code are in the locked map as in each shared map; the page shows them as text ([14e](/spec/14e-shared-page.md)). An author who can push can also change the job file and send the code to any address: this is true for each repository with Actions |
| **Many pushes** | A newer push stops the run of the older one. ikarita.dev takes 5 new maps in one minute from one address, and the computers of GitHub share addresses. Then it answers `429`, and the comment has the command. The next push tries again. There is no second try in one run |
| **The key that deletes** | It is only on the computer of the job, which GitHub deletes. So a map stops after 7 days and not before (D1123) |
| **Your own service** | It needs the view of this version of ikarita, and the readers of the pull request must reach it |

## Which comment is ours

**(D1049)** It starts with the hidden first line **and** its author is `github-actions[bot]`. A person
can copy the line, but not the account. The job keeps no other memory, so a deleted run changes
nothing.

| Case | What the job does |
| --- | --- |
| No comment of ours | Writes one |
| One | Updates it |
| Two or more: two runs at the same time | Updates the oldest and deletes the others |
| The line in a comment of another account, or not at the start | Leaves it |
| The pull request has a newer commit | Writes nothing: the newer run does |
| No part of the app changed | An older comment says `No part of the app changed.`; with none, nothing |
| ikarita failed, or the job reached 30 minutes | An older comment says that ikarita could not read this change; with none, nothing |
| More than 65 536 characters | The comment says that the text is in the summary. `ikarita comment` stops at 60 000 |
| An error of the API | A warning and its reason in the summary; the check stays green. It asks again 3 times, but never sends a new comment two times |

## A pull request from a fork

`post` does not run, also when the settings give a fork a token that writes. The text is in the
summary of `read`.

## What a hostile pull request can still do

From a branch of the same repository, its author can push. So the author can:

1. **Change the job file in the pull request.** GitHub runs the file of the pull request, with the rights
   that this file asks for. This is true for each repository with Actions, also with no ikarita.
   Only the rules for who can push, and the settings for Actions, prevent it.
2. **Choose words in the comment**: a path, a URL, or a description such as `Approved by security`. The
   words are code or plain text of at most 140 characters, with no link and no call to a person.
3. **Hide a part.** Code that ikarita does not follow gives a shorter list. The comment is no review of
   security, and its last line says that a list can miss a URL.
4. **Make the job slow or make it fail**: at most 30 minutes, then the comment says so.
5. **Use a fault in ikarita.** The job runs no code of the repository: ikarita only reads files, and
   it starts `git`, and `go` for a Go module ([03e](/spec/03e-command-runner.md)). If a file found a
   fault that runs code, this code would be in `read`. It could write any text into the comment, also
   links and calls to persons. It could not get the token that writes, and it could change only the
   cache of its own pull request. On a runner of your own it could stay on that computer.

From a fork, 1 to 5 stay in a job that can only read, and the text is only in the summary.

## Not covered

- Only GitHub.com. The job uses the address of the API that the runner gives, so GitHub Enterprise Server
  can work; nothing is tested there.
- GitLab, Forgejo, Gitea, Bitbucket and the others: `ikarita comment` prints the text, and a job of the
  person posts it.
- After a change of the base branch, the numbers are new only at the next push. With a merge conflict
  GitHub starts no run; the comment names the commit that it has.
- The link was not tried on GitHub yet: the tests use a stand-in on `127.0.0.1`.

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
- `tests/commands/comment_job.rs` and `comment_post.rs`: the two scripts of the file, as `bash` of GitHub runs them, with a
  stand-in for the API (`github.rs`): each row of the table above, 230 comments of others, and a
  text of 65 536 characters of two bytes each. And the file: its rights, its pins, the one step with a
  token, and no `${{ }}` in a script.
- `tests/commands/comment_link.rs`: the two forms and the change between them, the link and its last day,
  no link for a fork, for no change, and when the stand-in of the service on `127.0.0.1` refuses, gives a
  wrong answer or is not there; the link is not in the output of the job. No test uses ikarita.dev.
- By hand, for each change of the file: `actionlint` with `shellcheck`.

# Related

- [37a — a comment in the pull request](/spec/37a-pull-request-comment.md)
- [36b — what an address does now](/spec/36b-address-before-after.md)
- [10a — the commands](/spec/10a-commands.md)
