---
type: Spec
title: "ikarita v0 spec — the Go reader: descriptions, relations and tags"
description: "How the Go reader of ikarita v0 reads the package doc comments, gives the relations from Go imports, and gives the tags of a Go package."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-24T16:53:32+09:00" }
---

This file is the second of three files on the Go reader. It specifies the
descriptions of Go packages and Go modules, the relations from Go imports,
and the tags. [The Go reader](/spec/05a-go-reader.md) defines the words
"built file", "parse", "string literal", "module path" and "short path",
and gives the parts. [The Go reader: patterns](/spec/05c-go-patterns.md)
gives the entry points and the entries of "what the map did not look for".

# Descriptions

The description of a Go package is its package doc comment (D52). `go list`
gives only its first sentence in `Doc`, so the reader reads the comment
itself, with these steps:

1. Take the built files that parse, in byte order of the file name.
2. In each file, the **comment groups** before the `package_clause` are
   the runs of tree-sitter `comment` nodes in which each comment starts on
   the line where the one before it ends, or on the next line. The **doc comment of
   the file** is the group whose last comment ends on the line just before
   the line of `package_clause`. A blank line between the comment and
   `package` means no doc comment. So a `//go:build` line followed by a
   blank line is not part of it.
3. Make the text of each group by the rules of Go:
   1. For a `//` comment: remove `//`. When the rest starts with a space,
      remove that one space. Else, when the rest is a **directive**, drop
      the whole line. A directive is a rest that starts with `line `,
      `extern ` or `export `, or that has the form
      `<lowercase letters and digits>:<a lowercase letter or digit>…`
      (`go:build`, `go:generate`, `nolint:all`).
   2. For a `/* */` comment: remove `/*` and `*/`, and split the rest at
      each line end.
   3. Remove the spaces and tabs at the end of each line. Remove the empty
      lines at the start. Change each run of empty lines inside the text
      to one empty line.
4. A text that is empty is no doc comment.
5. The doc comment of the package is the text of each file that has one,
   in the order of step 1, joined with one empty line. This is the rule of
   the Go library `go/doc`, so the text is what `go doc` shows. `doc.go`
   has no special place; a package has normally one such file.
6. The `place` is the file and the line of the first comment line whose
   text the result keeps, in the first group that gives text (a directive
   line, an empty line and a line with only `/*` do not count).
   `lastLine` is in the same file: the line of the last comment line
   whose text the result keeps (a directive line or an empty line at the
   end does not count). So when two files give text, `place`
   and `lastLine` are both those of the first file, in byte order of the
   file name; the text of the second file has no line of its own.

The line `// Package sync copies …` stays as written: the description is
the doc comment as the code writes it (D52). The core makes the text
uniform and cuts the first sentence (see
[The content of a part](/spec/02b-part-content.md)). `manifestDescription` is
null for each Go part.

The description of a Go module is the doc comment of its root package
(D112): the same `Text`, with the same `place`. A Go module with no root
package has none, and shows "no description yet" (D52).

# Relations

A Go import gives "Go package uses Go package" (D45). It is exact (D48),
with the fact `go-import`.

1. Make the **import table**: for each Go package of each Go module of the
   repository, the module path, `/` and the short path (the module path
   only for `.`) give that package. When two Go packages give the same
   import path (two `go.mod` with the same module path), the path is
   **ambiguous** and is not in the table.
2. For each Go package A, each built file F of A that parses, and each
   `import_spec` in F: let P be the value of its `path` string literal.
3. Skip P when it is `C`. Else, when P is in the table and names the
   package B, and B is not A, give
   `UsesFact { from: A, to: B, fact: "go-import", place: { path: F, line: <the line of the import_spec> } }`.
4. When P is ambiguous, give no relation, and give the entry of
   [the patterns](/spec/05c-go-patterns.md) with that place.
5. For one A, one B and one F, give only the fact with the lowest line.
   The core merges the facts into one relation for each pair (see
   [The content of a part](/spec/02b-part-content.md)).

- An import with the name `_` (blank) or `.` (dot), or with an alias, is
  still an import: it counts.
- No relation from: the standard library and third-party modules (not in
  the table), test files, files of other systems, a file that does not
  parse.
- The relation is exact because the import path names one package of the
  repository by the module path of its `go.mod`. The reader does not read
  `replace` directives, and it ignores the result of `go` for the import
  (a workspace module that `go.mod` does not require is still a relation).
- Go packages never contain each other, so no relation is between a part
  and a part that contains it.

# Folders

The reader gives the paths that the code reads (`reads`) and the folders
that it serves (`served`), also of `//go:embed`. The calls, the start of
each path and what is no content are in
[the content folders and the static folders](/spec/28a-content-and-static-folders.md)
(D713 to D719). A file gives its folders in the parse child; what an
embedded folder is for is known only when each package is read, because a
file server can get it through another package.

# Tags

A tag names an important third-party Go module (D35). The reader has one
fixed list, in one place in its code. Each entry is a **module path
family** and its tag:

| Module path family | Tag | What it is |
| --- | --- | --- |
| `github.com/go-chi/chi` | `chi` | router |
| `github.com/gin-gonic/gin` | `gin` | web framework |
| `github.com/labstack/echo` | `echo` | web framework |
| `github.com/gofiber/fiber` | `fiber` | web framework |
| `github.com/gorilla/mux` | `gorilla/mux` | router |
| `github.com/julienschmidt/httprouter` | `httprouter` | router |
| `github.com/spf13/cobra` | `cobra` | command-line framework |
| `github.com/urfave/cli` | `urfave/cli` | command-line framework |
| `github.com/alecthomas/kong` | `kong` | command-line framework |
| `github.com/charmbracelet/bubbletea` | `bubbletea` | terminal interface |
| `github.com/jackc/pgx` | `pgx` | PostgreSQL driver |
| `github.com/lib/pq` | `pq` | PostgreSQL driver |
| `github.com/go-sql-driver/mysql` | `mysql` | MySQL driver |
| `github.com/mattn/go-sqlite3` | `go-sqlite3` | SQLite driver |
| `modernc.org/sqlite` | `sqlite` | SQLite driver |
| `github.com/redis/go-redis` | `go-redis` | Redis client |
| `go.mongodb.org/mongo-driver` | `mongo-driver` | MongoDB driver |
| `gorm.io/gorm` | `gorm` | database library |
| `github.com/jmoiron/sqlx` | `sqlx` | database library |
| `entgo.io/ent` | `ent` | database library |
| `github.com/uptrace/bun` | `bun` | database library |
| `github.com/modelcontextprotocol/go-sdk` | `modelcontextprotocol/go-sdk` | MCP library |
| `github.com/mark3labs/mcp-go` | `mcp-go` | MCP library |
| `github.com/universal-tool-calling-protocol/go-utcp` | `go-utcp` | UTCP library |
| `google.golang.org/grpc` | `grpc` | gRPC |

1. A Go package has the tag of an entry when one of its built files that
   parse has an import whose path P is the family F, or starts with F and
   `/`. So `github.com/go-chi/chi/v5` and
   `github.com/go-chi/chi/v5/middleware` give `chi`.
2. Only a Go package has tags. A Go module has none (see
   [The parts](/spec/02a-parts.md)).
3. The tags of a part are unique and in byte order.

The tag is the last segment of the module path, without a major version
suffix (`/v2`, `/v5`). When that segment does not name the library (`mux`,
`cli`, `go-sdk`), the tag is the two last segments with `/`. The rule for
a new entry: the module is a web, interface, command-line or storage
framework, an MCP, UTCP or gRPC library, or a database client, and its
presence tells a reader what the package does or offers. A general
helper (`testify`, `zap`, `errors`, `uuid`) is not an entry. A new entry comes with a change of an
example repository (D77).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D35 | Tags |
| D45, D48 | Relations |
| D52 | Descriptions |
| D77 | Tags |
| D112 | Descriptions |

# Related

- [The Go reader](/spec/05a-go-reader.md)
- [The Go reader: patterns](/spec/05c-go-patterns.md)
- [The content of a part](/spec/02b-part-content.md)
- [The parts](/spec/02a-parts.md)
