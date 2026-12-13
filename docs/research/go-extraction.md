---
type: Research
title: "What can be extracted from a Go repository"
description: "The go command gives modules, packages, imports, package docs and main packages fast and exactly; parsing gives exported items and item docs without a toolchain; types, interface implementations and call graphs need a type-check; HTTP routes, cobra commands, flags and MCP tools need syntax-pattern matching."
x-ikarita-status: verified
tags: [archiframe, research, go, extraction]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-11T15:43:53+09:00" }
---

# What can be extracted from a Go repository

Scope: which architecture facts a tool can get from a Go repository with no
setup for each repository. Sources are numbered at the end. `[L]` marks a
claim that I checked on this machine (Go go1.27.2, darwin/arm64). Facts are
as of 2026-12-11.

## Findings in brief

- The `go` command is the best cheap source. `go list -json ./...` gives
  modules, packages, package names, `main` packages, direct imports, all
  dependencies, package doc text, files, test imports and embed patterns
  [1][L]. It runs in well under one second on a 358-package tree [L]. It
  does not compile code unless you ask for `-export` [1][L].
- `go list` must run inside a module. A repository with `cli/go.mod` beside a
  Rust app needs a file walk to find each `go.mod` (or a `go.work`) first.
  From a folder with no `go.mod`, `go list ./...` fails [L].
- Parsing alone (`go/parser` + `go/doc`, or tree-sitter) gives every
  declaration, exported items and their doc comments. It needs no type
  information and is very fast: about 2.25 million lines of Go in about
  1.1 s, one thread [L][17].
- Interface implementations, exact call targets and "who uses this item" need
  a type-check (`go/types` through `go/packages`, `gopls`, or `scip-go`).
  That needs all dependency modules on disk. It is seconds, not milliseconds
  [5][15][L].
- Call graphs come from `golang.org/x/tools/go/callgraph`. `static` and `cha`
  work on a library. `rta` and `vta` give better results for dynamic calls but
  `rta` needs a whole program from `main` [7][9][10][11]. No call graph sees
  calls through `reflect` [30].
- Entry points: only `main` packages are an exact fact (`Name == "main"` in
  `go list`) [1]. HTTP routes, cobra commands, `flag` definitions and MCP
  tool definitions are ordinary function calls. A tool finds them by matching
  call patterns on the syntax tree. Type information makes the match exact
  about WHICH function is called, but the route string or tool name can be
  computed at run time, so the result stays a heuristic [34][35][36][37].
- A Rust tool can (a) run `go list -json` as a subprocess and parse a stream of
  JSON objects, and (b) parse with the `tree-sitter-go` crate with no Go
  toolchain [1][28][29][L]. Without a toolchain you lose exact import-path to
  module mapping, build tags, dependency packages, all type facts and all
  call graphs.

## 1. `go list -json` (and `-deps`, `-m`, `-find`, `-export`)

Facts given [1][L]:

- Per package: `Dir`, `ImportPath`, `Name` (`main` marks a command), `Doc`
  (the package doc comment, first sentence), `Module` (path, version, main
  flag, `go.mod` path), `GoFiles`, `CgoFiles`, `TestGoFiles`, `XTestGoFiles`,
  `IgnoredGoFiles`, `Imports`, `ImportMap`, `Deps`, `TestImports`,
  `XTestImports`, `EmbedPatterns`, `EmbedFiles`, `Incomplete`, `Error`,
  `DepsErrors`, `DepOnly`, `Standard`.
- `-deps` adds every dependency package, in depth-first post-order. `Deps`
  lists all transitive imports [1][L].
- `-m -json all` lists modules in the build list: `Path`, `Version`,
  `Replace`, `Main`, `Indirect`, `GoMod`, `GoVersion` [1][3][L].
- `-json=Field1,Field2` prints only the named fields and may skip work [1][L].
- `-find` skips dependency resolution. `Imports` and `Deps` are then empty
  [1][L].
- `-e` keeps going on broken packages and puts errors into the JSON [1].
- No exported items. No item docs. No call relations. No implementations.

Cost [L]:

- Demo module (2 packages): 0.13 s. `$GOROOT/src` (358 packages): 0.57 s.
  `-deps` on `std` (381 packages, two fields): 0.15 s.
- `-export` compiles packages: 4.9 s wall time for `cmd/go` and its
  dependencies, with a warm build cache [L]. Avoid it.
- Network: if a required module is not in the module cache, the `go` command
  fetches it from `GOPROXY` [3]. `GOPROXY=off` forbids all network access [3].
  `-mod=readonly` is the default and stops edits to `go.mod` [3]. If `go.mod`
  asks for a newer Go than the installed one, the default `GOTOOLCHAIN=auto`
  downloads a toolchain; `GOTOOLCHAIN=local` refuses instead [4]. A safe
  default for archiframe is `GOPROXY=off GOTOOLCHAIN=local GOFLAGS=-mod=readonly`
  plus `-e`, then show errors as "incomplete" (my inference; the offline run
  worked on the demo module [L]).

Output format: the output is a stream of JSON objects, one after another, not
one JSON array [L]. The field list is documented in `go help list` [1]. I
found no written promise that the JSON schema is stable. In practice it is
the base of `go/packages` [5]. Status: not verified as a formal guarantee.

Maintained: part of the Go distribution. BSD-3-Clause.

Entry points: `Name == "main"` is exact [1]. Nothing else.

## 2. `go mod graph`

- Facts: the module requirement graph, with replacements applied. One line
  per edge: `module requirement`, each as `path@version`; the main module has
  no version [2][L].
- Cost: fast, text only [L]. May need modules' `go.mod` files from the module
  cache or the network [3].
- Format: plain text, two space-separated fields. Simple and stable in shape
  [2].
- No package-level facts. Useful for "which third-party modules", not for the
  inside of a repository.

## 3. `golang.org/x/tools/go/packages`

- A Go library that loads packages. By default it calls the `go` command
  (`go list`) under the hood [5]. A build system can plug in its own loader
  with `GOPACKAGESDRIVER` [5].
- `LoadMode` bits pick the facts: `NeedName`, `NeedFiles`,
  `NeedCompiledGoFiles`, `NeedImports`, `NeedDeps`, `NeedExportFile`,
  `NeedTypes`, `NeedSyntax`, `NeedTypesInfo`, `NeedTypesSizes`,
  `NeedForTest`, `NeedModule`, `NeedEmbedFiles`, `NeedEmbedPatterns`,
  `NeedTarget` [5].
- With `NeedSyntax | NeedTypes | NeedTypesInfo` you get the parsed files and
  full `go/types` data: every definition, every use, every type [5][15].
- Cost: "Modes that require more information tend to be slower" [5]. Type
  information needs all dependencies. The doc warns of open bugs between mode
  bits [5].
- Format: a Go API, so archiframe would need a small Go helper binary to use
  it (my inference).
- Version: x/tools v0.54.0, 2026-12-09 [6]. BSD-3-Clause [5].

## 4. Call graphs: `go/callgraph` (static, CHA, RTA, VTA) and the `callgraph` command

All four work on SSA form (`golang.org/x/tools/go/ssa`), which is built from
fully type-checked code [10][11][12]. So all need a full type-check of the
program and its dependencies.

- Model: nodes are functions; edges are call sites [7].
- `static`: only static call edges. Not sound for dynamic calls [8][12].
- `cha`: Class Hierarchy Analysis. It computes the whole "implements"
  relation ahead of time. It is sound on partial programs, such as libraries
  with no `main`, but adds false edges for types never created [9].
- `rta`: Rapid Type Analysis. Fast. Roots must be `main` and `init`
  functions of a complete program. Gives reachable functions and runtime
  types. Reflection edges are not in the graph [10].
- `vta`: Variable Type Analysis. Refines an initial graph (CHA by default).
  Sound only if the initial graph is sound; does not cover reflection and
  `unsafe`. Marked experimental: "its interface is subject to change" [11].
- The `callgraph` command: `-algo=static|cha|rta|vta` (default `rta`),
  `-test`, `-tags`, and `-format` with `digraph`, `graphviz`, or a Go
  template. Template fields per edge: `Caller`, `Callee`, `Filename`,
  `Offset`, `Line`, `Column`, `Dynamic` ("static" or "dynamic"),
  `Description` [12]. The help text says the algorithms are "ordered by
  increasing precision ... (and thus also computational cost)" [12].
- Cost: no numbers in the docs. Not verified locally (the tool is not
  installed; I did not install it).
- Format: the template output is under your control, so it is stable enough.
  The `vta` Go API is not stable [11].
- Version: x/tools v0.54.0, 2026-12-09. BSD-3-Clause [6][7].

Related: `deadcode` (same module) uses RTA from `main` packages. It prints
unreachable functions as JSON, and `-whylive=FUNC` prints one shortest call
path from `main` [13]. It ignores `//go:linkname` and sees one
GOOS/GOARCH/tags setting only [13]. This is a ready "is this used?" signal.

## 5. `go/ast` + `go/parser` + `go/types` (+ `go/importer`)

- `go/parser` + `go/ast`: the syntax tree of each file, with comments.
  Gives every declaration (funcs, methods with receiver, types, interfaces
  and their method lists, consts, vars), import specs, and every call
  expression by name [14]. No toolchain needed beyond the library itself.
  Speed [L]: 5,013 files (about 2.25 M lines) in about 1.1 s, one thread.
- `go/types`: name resolution, constants, and the type of every expression
  [15]. `types.Info` maps: `Types`, `Instances`, `Defs`, `Uses`, `Implicits`,
  `Selections`, `Scopes`, `InitOrder`, `FileVersions` [15][L]. `Implements`,
  `AssignableTo` and `MissingMethod` answer "does type T implement interface
  I" exactly [15].
- `go/types` needs an importer for dependencies. It errors if an import is
  needed and no importer is set [15]. `importer.ForCompiler(fset, "source",
  nil)` type-checks dependencies from source; it fails where an API depends on
  cgo [16]. With `Config.Error` set, checking continues past errors and gives
  partial results [15].
- Speed [L]: type-checking `net/http` (33 files) with all dependencies from
  source took 0.63 s.
- Format: Go API, covered by the Go 1 compatibility promise as part of the
  standard library (inference; the promise is general).

## 6. `go doc` and `go/doc`

- `go/doc` turns parsed files into a doc model: `Package` (`Doc`, `Name`,
  `ImportPath`, `Imports`, `Filenames`, `Notes`, `Consts`, `Types`, `Vars`,
  `Funcs`, `Examples`), `Type` (with its `Methods` and constructor `Funcs`),
  `Func` (`Doc`, `Name`, `Decl`, `Recv`) [17]. `Package.Synopsis` gives the
  first sentence [17].
- It works on the syntax tree only. My probe ran it after `go/parser` with no
  type-check [L]. The caller must pick the files for the build context [17].
- Default mode keeps exported items only; `AllDecls` keeps all [17].
- `go doc` (command): text output only. Flags `-all`, `-c`, `-cmd`, `-short`,
  `-src`, `-u`, `-ex`, `-http`. No JSON flag [18][L]. Good for people, poor
  for machines. Use `go/doc` in a helper instead.

## 7. `gopls` (LSP server, CLI, MCP)

- Facts through LSP: definition, references, implementation, type
  definition, document symbols, workspace symbols, call hierarchy (incoming
  and outgoing), type hierarchy, hover docs [19].
- Limits stated in the docs [19]:
  - Call hierarchy: "Dynamic calls are not included".
  - Implementation: no results for `any`; across packages only exported
    package-level types and their methods; generics may give false matches.
  - References: only for the build configuration of the file.
- Needs a full type-check of the workspace (it is the Go type checker in a
  server) [19]. Startup time on a large repository: not verified.
- The CLI is "for debugging and scripting (unstable)" [20]. The LSP protocol
  itself is stable.
- MCP: experimental built-in MCP server: `gopls mcp` (stdio) or
  `gopls serve -mcp.listen=...` [21]. Tool names are not listed on the page
  [21].
- Version: gopls v0.24.0, 2026-10-14; v0.25.0 pre-releases exist [22].
  BSD-3-Clause (x/tools) [6].
- For archiframe: possible to drive over LSP from Rust, but it is a
  long-running server with many round trips. A batch index (SCIP) is a
  better fit for "whole repository" facts (my inference).

## 8. SCIP index via `scip-go`

- `scip-go` writes a SCIP index for a Go module [23]. It calls the `go`
  command by default; it loads through the packages driver protocol, so it
  type-checks [23]. Running without `go` is "not properly implemented yet"
  [23].
- The SCIP schema holds, per symbol: definitions and references with ranges
  and roles, markdown `documentation`, `signature_documentation`, and
  `Relationship` entries with `is_implementation`, `is_reference`,
  `is_type_definition` [24]. Occurrences can carry an `enclosing_range` [24];
  `scip-go` sets it in its file visitor (seen in source, behaviour not
  verified) [23].
- So SCIP gives: exported and unexported items, item docs, references (who
  uses what), and interface implementations (`scip-go` has an
  `internal/implementations` package) [23]. It has no explicit call edges.
  A caller can be derived from "reference inside the enclosing range of a
  function" (inference; static calls only).
- Format: protobuf with a versioned schema. Rust bindings exist (`scip`
  crate 0.10.0, 2026-09-03) [24].
- Version: scip-go v0.2.10, 2026-11-20. Apache-2.0. The repository moved from
  `sourcegraph/scip-go` to `scip-code/scip-go` (GitHub redirects) [23].
- Speed: not verified (not installed).

## 9. `go-callvis`

- Draws a call graph with Graphviz, grouped by package and by receiver type.
  Focus on one package; filter by import prefix; hide the standard library
  [25].
- `-algo` accepts `static`, `cha`, `rta`, `vta` (default `static`) [25]. So
  it is a viewer on top of x/tools callgraph. Default focus is `main` [25].
- Output: interactive HTTP server (port 7878) or SVG/PNG/JPG files [25]. No
  machine format for facts.
- Version: v0.7.1, 2025-01-02; last commit 2025-11-30. MIT [25]. Low release
  activity. Useful as prior art for layout, not as a data source.

## 10. `goda`

- Package dependency analysis with a set language: `:import`,
  `:import:all`, `:all`, set arithmetic, `reach(...)`, `shared(...)`,
  `deadcode(...)`, and build-tag forms like `goos=windows(...)` [26].
- Commands: `graph` (DOT), `list`, `tree`, `cut` (packages with few dependents
  but large size impact), `weight` / `weight-diff` (binary size per symbol),
  `exec` [26]. `graph -type edges -f '<template>'` prints a text edge list
  [26].
- Package level only; no call graph [26]. It depends on `golang.org/x/tools`
  (go.mod) and its package set code calls `packages.Load` [26].
- Version: v0.10.2, 2026-10-13. MIT [26].

## 11. `go-arch-lint`

- Checks imports between "components" against rules in a hand-written
  `.go-arch-lint.yml` (components by path globs, `mayDependOn`, `canUse`)
  [27]. So it NEEDS setup for each repository and does not fit the
  "no setup" goal directly.
- `deepScan` ("advanced AST code analyse", default true since config v3) adds
  checks past plain imports [27]. Exact behaviour: not verified.
- `go-arch-lint graph` draws the component graph; `--json` output [27].
- Version: v1.19.3, 2026-11-28. MIT [27]. Prior art for "component" grouping.

## 12. tree-sitter with the Go grammar

- `tree-sitter-go`: grammar, `queries/highlights.scm` and `queries/tags.scm`,
  Rust crate `tree-sitter-go` [28][29].
- `tags.scm` already captures: function and method definitions with their
  doc comments (`@doc`), type definitions, call expressions by name
  (`@reference.call`), the package clause, imports, vars, consts [28].
- No Go toolchain needed. Error-tolerant parsing (tree-sitter design).
  Speed: not verified locally (grammar not installed).
- It does not know: which module an import path belongs to (unless you read
  `go.mod` yourself), build tags, which `pkg.Func` a selector call means when
  names shadow, method calls on values of unknown type, or any interface
  implementation.
- Version: grammar and crate v0.25.0, 2025-08-29; repository active
  (2026-11-30). MIT [28][29].

## 13. `govulncheck` (reachability example)

- Source mode: builds a call graph and reports only vulnerable functions
  that the code can reach, with call stacks (`-show traces`) [30].
- It treats function-pointer and interface calls conservatively, which can
  give false positives. Calls through `reflect` are invisible; `unsafe` may
  cause false negatives [30].
- Binary mode uses the symbol table and shows no call stacks [30].
- Output: `-json` streaming JSON, `-format sarif`, `-format openvex` [30].
  JSON stability is not stated [30].
- Needs network: queries `vuln.go.dev` unless `-db` points elsewhere [30].
- Version: v1.11.0, 2026-12-10. BSD-3-Clause [30][31].
- Lesson: exact reachability in Go is a type-checked, whole-program job, and
  even the Go team marks its limits.

## 14. Other serious tools

- `golang.org/x/exp/apidiff`: compares the exported API of two package or
  module versions and classifies each change as compatible or incompatible
  [32]. Needs `types.Package` (type-check) [32]. Good for "what changed" at
  the API level. Lives in `x/exp` (no stability promise; inference from the
  path).
- `ast-grep`: Rust CLI for structural search on tree-sitter trees; Go is a
  built-in language [33]. Candidate engine for entry-point patterns in a
  Rust tool. MIT, v0.51.3, 2026-11-16 [33].
- `deadcode`: see section 4 [13].

## Entry points: exact or pattern matching

| Entry point | How it is written | Exact? |
| --- | --- | --- |
| `main` package | `package main` | Exact from `go list` `Name` [1]. Also exact from parse. |
| `main` / `init` funcs | declarations | Exact from parse [14]. |
| net/http routes | `http.HandleFunc(pattern, h)`, `mux.Handle(pattern, h)`; pattern `[METHOD ][HOST]/[PATH]` with `{name}` wildcards [34] | Pattern match on calls. Types make the callee exact; the pattern string is exact only if it is a constant. |
| chi routes | `r.Get/Post/...`, `Method`, `Handle`, `HandleFunc`, `Route`, `Mount`, `Group` [35] | Pattern match. Full paths need nesting of `Route`/`Mount`. `chi.Walk` lists routes only at run time [35]. |
| cobra commands | `&cobra.Command{Use:, Short:, Long:, Run/RunE:}` and `parent.AddCommand(child)` [36] | Pattern match on composite literals and `AddCommand` calls. Tree is exact only when wiring is direct. `Commands()` works only at run time [36]. |
| `flag` usage | `flag.String/Int/Bool/...("name", default, usage)`, `flag.Var`, `FlagSet` [40] | Pattern match; names usually constants. |
| MCP tools (official SDK) | `mcp.AddTool(server, &mcp.Tool{Name:, Description:}, h)` [37] | Pattern match on call + literal. |
| MCP tools (mark3labs) | `s.AddTool(tool, handler)` with `mcp.Tool` [38] | Pattern match. |
| UTCP tools | Go client: `RegisterToolProvider`, `CallTool` [39] | Server-side definition pattern: not verified. |
| Bubble Tea TUI | `tea.NewProgram(model)` | Pattern match (not verified against docs). |

No tool in this list extracts routes, cobra trees, flags, or MCP tools as a
built-in fact. All need custom rules (my finding; I found no such feature in
[19][23][25][26][27]).

## How a Rust tool can get these facts

1. Subprocess `go list -e -json=<fields> ./...` in each module folder (find
   `go.mod` / `go.work` by a file walk). Parse a stream of JSON objects (for
   example `serde_json::Deserializer::into_iter`) [1][L]. Gives modules,
   packages, imports, `main`, package docs, files.
2. Parse with `tree-sitter-go` in process [29]. Gives declarations, exported
   items (capital first letter), item docs, call expressions by name, and
   entry-point patterns. Works with no Go toolchain.
3. For type facts: ship or build a small Go helper that uses `go/packages` +
   `go/types` + `go/callgraph` and prints JSON; or run `scip-go` and read the
   index with the Rust `scip` crate [5][23][24]. Both need a Go toolchain and
   the dependency modules.

What is lost with no Go toolchain:

- Import path to directory mapping for other modules, `replace` directives
  applied, vendoring, and `go.work` resolution (must be re-implemented by
  reading `go.mod`).
- Build tags and GOOS/GOARCH file selection.
- Dependency packages' source (the module cache may be empty).
- All type facts: interface implementations, the exact callee of a method
  call, generic instances.
- All call graphs (CHA/RTA/VTA) and reachability.
- Cgo-generated code.

## Table: fact × tool × cost × exactness

| Fact | Tool(s) | Cost | Exactness |
| --- | --- | --- | --- |
| Modules, versions, replacements | `go list -m -json all`, `go mod graph` [1][2] | < 1 s; may need network | Exact |
| Packages and their folders | `go list -json` [1] | < 1 s | Exact |
| Imports between packages | `go list` `Imports` [1]; tree-sitter / `go/parser` import specs [14][28] | < 1 s | Exact (go list); paths exact but module owner guessed (parse) |
| Transitive dependencies | `go list -deps` [1]; goda [26] | < 1 s | Exact |
| `main` packages | `go list` `Name` [1]; parse | < 1 s | Exact |
| Package doc | `go list` `Doc` [1]; `go/doc` [17]; tree-sitter comments | < 1 s | Exact |
| Exported items | `go/doc` [17]; `go/ast` [14]; tree-sitter [28]; SCIP [24] | ms to s | Exact from syntax |
| Item doc comments | `go/doc` [17]; tree-sitter `@doc` [28]; SCIP `documentation` [24] | ms | Exact |
| Who references an item | `go/types` `Uses` [15]; gopls [19]; SCIP [24] | type-check (s) | Exact for one build config |
| Interface implementations | `go/types.Implements` [15]; gopls [19]; SCIP `is_implementation` [24]; CHA [9] | type-check (s) | Exact (gopls has stated gaps [19]) |
| Static call edges | callgraph `static` [8]; gopls call hierarchy [19]; tree-sitter by name [28] | type-check, or ms for names only | Exact with types; name guess without |
| Dynamic call edges | CHA, RTA, VTA [9][10][11] | whole-program SSA; RTA/VTA costlier | Over-approximation; no reflection |
| Reachable / dead functions | RTA, `deadcode` [10][13] | whole program from `main` | Sound except reflection, linkname |
| HTTP routes, cobra commands, flags, MCP tools | custom syntax patterns (tree-sitter, ast-grep, `go/ast`) [33][34][35][36][37] | ms | Heuristic |
| API change between versions | `apidiff` [32] | type-check two versions | Exact for API, not behaviour |
| What changed (files) | git (out of scope) + `go list` file lists [1] | ms | Exact |

## Cheap and exact

- Modules, module versions, replacements (`go list -m -json all`) [1].
- Packages, folders, files, test files, embed files (`go list -json`) [1].
- Direct imports and transitive dependencies between packages [1].
- `main` packages (command entry points) [1].
- Package doc comments (`go list` `Doc`, `go/doc`) [1][17].
- Declarations, exported items and item doc comments from syntax
  (`go/parser` + `go/doc`, or tree-sitter `tags.scm`) [14][17][28].

## Possible but costly

- Interface implementations and "who uses this item" (needs a type-check of
  the code and all dependencies; gopls, SCIP, `go/types`) [15][19][24].
- Static call graph with exact callees (SSA, `static` algorithm) [8].
- Dynamic call graph and reachability (CHA for libraries; RTA/VTA from
  `main`) [9][10][11]; dead code (`deadcode`) [13].
- Exported API diff between two commits (`apidiff`) [32].
- Any of these offline only when the module cache is already full [3].

## Cannot be extracted without inference

- HTTP routes and their handlers (`http.HandleFunc`, `mux.Handle`, chi
  `Get`/`Route`/`Mount`) [34][35].
- The cobra command tree, Bubble Tea programs, and `flag` definitions
  [36][40].
- MCP and UTCP tool definitions [37][38][39].
- "What each part does" beyond its doc comment (a summary is inference).
- Calls through `reflect`, `//go:linkname`, and code that is live only under
  other build tags [10][13][30].
- Grouping of packages into higher-level "components" (go-arch-lint needs a
  hand-written file for this) [27].

## Sources

1. `go help list` / cmd/go, "List packages or modules": https://pkg.go.dev/cmd/go#hdr-List_packages_or_modules
2. `go mod graph`: https://go.dev/ref/mod#go-mod-graph
3. Go Modules Reference (`-mod`, `GOPROXY`, `go list -m`): https://go.dev/ref/mod
4. Go Toolchains (`GOTOOLCHAIN`): https://go.dev/doc/toolchain
5. `golang.org/x/tools/go/packages`: https://pkg.go.dev/golang.org/x/tools/go/packages
6. `golang.org/x/tools` versions: https://pkg.go.dev/golang.org/x/tools?tab=versions and https://proxy.golang.org/golang.org/x/tools/@latest
7. `go/callgraph`: https://pkg.go.dev/golang.org/x/tools/go/callgraph
8. `go/callgraph/static`: https://pkg.go.dev/golang.org/x/tools/go/callgraph/static
9. `go/callgraph/cha`: https://pkg.go.dev/golang.org/x/tools/go/callgraph/cha
10. `go/callgraph/rta`: https://pkg.go.dev/golang.org/x/tools/go/callgraph/rta
11. `go/callgraph/vta`: https://pkg.go.dev/golang.org/x/tools/go/callgraph/vta
12. `cmd/callgraph` source and usage: https://github.com/golang/tools/blob/master/cmd/callgraph/main.go
13. `cmd/deadcode`: https://pkg.go.dev/golang.org/x/tools/cmd/deadcode
14. `go/ast` and `go/parser`: https://pkg.go.dev/go/ast and https://pkg.go.dev/go/parser
15. `go/types`: https://pkg.go.dev/go/types
16. `go/importer`: https://pkg.go.dev/go/importer
17. `go/doc`: https://pkg.go.dev/go/doc
18. `go doc` command: https://pkg.go.dev/cmd/go#hdr-Show_documentation_for_package_or_symbol
19. gopls navigation features: https://go.dev/gopls/features/navigation
20. gopls features index (CLI "unstable"): https://go.dev/gopls/features/
21. gopls MCP server: https://go.dev/gopls/features/mcp
22. gopls latest version: https://proxy.golang.org/golang.org/x/tools/gopls/@latest
23. scip-go: https://github.com/scip-code/scip-go (releases: https://github.com/scip-code/scip-go/releases)
24. SCIP schema and bindings: https://github.com/scip-code/scip/blob/main/scip.proto and https://crates.io/crates/scip
25. go-callvis: https://github.com/ondrajz/go-callvis
26. goda: https://github.com/loov/goda
27. go-arch-lint: https://github.com/fe3dback/go-arch-lint and https://github.com/fe3dback/go-arch-lint/blob/master/docs/syntax/README.md
28. tree-sitter-go and its tags query: https://github.com/tree-sitter/tree-sitter-go and https://github.com/tree-sitter/tree-sitter-go/blob/master/queries/tags.scm
29. `tree-sitter-go` Rust crate: https://crates.io/crates/tree-sitter-go
30. govulncheck: https://pkg.go.dev/golang.org/x/vuln/cmd/govulncheck
31. govulncheck latest version: https://proxy.golang.org/golang.org/x/vuln/@latest
32. apidiff: https://pkg.go.dev/golang.org/x/exp/apidiff
33. ast-grep: https://github.com/ast-grep/ast-grep and https://ast-grep.github.io/reference/languages.html
34. `net/http` ServeMux: https://pkg.go.dev/net/http#ServeMux
35. chi v5: https://pkg.go.dev/github.com/go-chi/chi/v5
36. cobra: https://pkg.go.dev/github.com/spf13/cobra
37. MCP Go SDK: https://pkg.go.dev/github.com/modelcontextprotocol/go-sdk/mcp
38. mark3labs mcp-go server: https://pkg.go.dev/github.com/mark3labs/mcp-go/server
39. go-utcp: https://github.com/universal-tool-calling-protocol/go-utcp
40. `flag` package: https://pkg.go.dev/flag
