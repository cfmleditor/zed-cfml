# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

## [0.2.39]

### Added

- A `clif` context server for Zed's agent: `clif mcp`, run in the project's directory with the clif the language server uses, serving unresolved calls, references, call explanations, outlines, type hierarchies, CFML documentation, structure and format checks, and routes. Settings under `context_servers.clif.settings`: `lint`, `debug`, `db`, `watch`, `tools` and `daemon` (on by default, sharing the language server's index).

## [0.2.38]

### Added

- A `CFML` debug adapter for Adobe ColdFusion and Lucee (7.1+): attach from `.zed/debug.json` (or the new-session form) via `clif debug --dap` (requires `clif` v0.9.0+). For Lucee projects (`cfmlEngine`: `lucee`), `clif` proxies to Lucee's Extension Debugger. Supports `host`/`hostName`, IPv6 bracketing, `--engine` override, and Windows WASI path resolution.

## [0.2.37]

### Changed

- Update `tree-sitter-cfml` grammar to v0.26.47 (`<cfinput>` and 14 other CFML tags are now void tags; `cfquery` scanner refuses undeclared external tokens).

## [0.2.36]

### Changed

- Update `tree-sitter-cfml` grammar and queries to v0.26.46 (10–13% smaller parse tables, 55–80% fewer large-state GLR conflicts, ~20–26% faster `cfml`/`cfquery` parsing).
- Update `Cargo.lock` dependencies.

## [0.2.35]

### Changed

- **Breaking:** the language server id is now `clif` instead of `cfmleditor-lsp`, so Zed shows clif in the language server menu and logs. Settings keyed by the old id stop applying and need renaming:
  - `"lsp": {"cfmleditor-lsp": …}` becomes `"lsp": {"clif": …}`.
  - `"language_servers"` lists for `CFML (Tag)`, `CFML (Script)` or `CFML (Query)` that name `cfmleditor-lsp` (for example `"!cfmleditor-lsp"` to turn it off) need `clif` instead. Until they are updated, a server you had turned off will start again.

## [0.2.34]

### Removed

- Support for the pre-rename `cfmleditor-lsp` binary: the extension now only looks for `clif` on PATH and downloads the `clif-<platform>` release asset.

## [0.2.33]

### Changed

- The language server is now **clif** (formerly cfmleditor-lsp), downloaded from `cfmleditor/clif`. A `clif` or `cfmleditor-lsp` on PATH is still used, and a release from before the rename still downloads through its `cfmleditor-lsp` asset. The language server id stays `cfmleditor-lsp`, so `lsp.cfmleditor-lsp` settings keep working.

## [0.2.32]

### Changed

- Update `tree-sitter-cfml` grammar to v0.26.42

### Fixed

- The `${` opening Lucee's ordered struct literal (`${ a: 1 }`, new in grammar
  v0.26.42) was unhighlighted in cfscript. It shares its token with template
  substitution, whose rule did not reach it.

## [0.2.31]

### Removed

- All nine `cfmleditor-lsp` tasks, and the shell resolver each one opened with to find
  the binary the extension downloads. Zed's extension reviewers asked for server
  features to be reached through the language server rather than through tasks that
  probe the extension's work directory, and every task but one already had a server
  route:

  | Task | Use instead |
  | --- | --- |
  | Scan Workspace for Parse Errors | `lsp command selector: toggle` → `cfmleditor.scanWorkspace` (Zed 1.21+); results land in the project diagnostics |
  | Scan Current File for Parse Errors | Diagnostics, shown as you edit |
  | Format Current File | `editor: format` |
  | Unresolved Calls in Workspace | Diagnostics, or the report below |
  | Export Unresolved Calls Report | Code action (`cmd-.`) "Export unresolved calls report for the workspace" |
  | Export CFLint Report | Code action "Export CFLint report for the workspace" |
  | References to Symbol at Cursor | Find All References, or the "Find all references" code action |
  | Dependency Graph for Current File | Code action "Export dependency graph for …" |
  | Explain Call Resolution at Cursor | Code action "Explain call resolution on line N", or `cfmleditor.explainCall` in the picker (cfmleditor-lsp 0.3.7, which the extension downloads) |

  `cargo xtask gen-tasks` is gone with them.

## [0.2.30]

### Changed

- Update `tree-sitter-cfml` grammar to v0.26.37

## [0.2.29]

### Added

- "CFML: Export Unresolved Calls Report" and "CFML: Export CFLint Report" tasks.
  They run `cfmleditor-lsp unresolved --write` and `cfmleditor-lsp cflint --write`
  on the worktree, writing the known-issues reports the server shows as
  diagnostics. Both need cfmleditor-lsp 0.3.4 or later, which the extension
  downloads unless a `cfmleditor-lsp` on `PATH` is older.

### Fixed

- Tasks starting a language server that never exits instead of running their
  command. Zed can append a task's arguments to its command text, and the
  resolver forwarded `$0`, which is then the shell, ahead of them: "CFML:
  Unresolved Calls in Workspace" ran `cfmleditor-lsp /bin/zsh unresolved
  <root>`, and with no subcommand first the binary is the LSP server, waiting
  on stdin. `$0` is now forwarded only when it is not the shell, so the
  arguments arrive whether Zed appends them or passes them separately, and the
  xtask check runs every task both ways.

## [0.2.28]

### Changed

- Update `tree-sitter-cfml` grammar to v0.26.35

## [0.2.27]

### Fixed

- Tasks silently doing nothing when a shell alias or function shadows
  `cfmleditor-lsp`. The resolver accepted `command -v`'s output on `[ -n ]`, but
  `command -v` reports aliases and functions too, and Zed runs tasks through an
  interactive shell that has sourced the user's rc file, so a function of that name was
  exec'd instead of the binary and the task exited 0 as if it had worked. The resolver now
  requires an absolute path and a real executable, falling through to the extension work
  directory otherwise.
- Tasks not finding a symlinked binary. The fallback `find` used `-type f`, which skips
  the symlink that `make link` in the cfmleditor-lsp repo puts on `PATH`. It matches
  `-type l` as well now; the type test cannot simply be dropped, since `[ -x ]` is true
  for a directory.

### Changed

- `languages/<lang>/tasks.json` is now generated by `cargo xtask gen-tasks` from a single
  `TASKS`/`TASK_RESOLVER` definition in `xtask/src/main.rs`, and `cargo xtask lint` fails
  when any of the three is stale. The three files are byte-identical by necessity (Zed
  loads tasks per language directory) and were maintained by hand with a `cp` step, which
  put 21 copies of the resolver in the tree with nothing to catch one drifting.

## [0.2.26]

### Added

- Tasks for `cfmleditor-lsp`: explain call resolution at cursor, unresolved calls in
  workspace, references to symbol at cursor, dependency graph for current file
- Highlights for the cfscript nodes added in grammar v0.26.34 — three further spellings
  of a colon separator (`cfparam (name:"x")`, `msSQL.class: 'v';`,
  `mySuccess():function(){}`), `statement_identifier`, and `access_type` on a variable
  declaration
- Java injection for inline Lucee `java { ... }` blocks

### Changed

- Update `tree-sitter-cfml` grammar to v0.26.34

### Fixed

- Tasks resolve the `cfmleditor-lsp` binary rather than assuming it is on `PATH`, so
  they work with the copy the extension downloads. Previously every task failed with
  `command not found` for anyone who had not installed the server separately.

## [0.2.25]

### Added

- Highlights for the new grammar's `->` operator, `array_return_suffix`
  (`User[] function getUsers()`) and `type_prefix` (`new java:java.io.File(...)`)

### Changed

- Update `tree-sitter-cfml` grammar

## [0.2.24]

### Added

- SQL and tag injections for cfscript (`queryExecute("...")` bodies and ` ``` ` template blocks)
- `cf_comment` highlighting, overrides, and text objects for cfscript

### Fixed

- cfscript: unary operators (`!`, `~`, `NOT`), shift and Lucee inequality operators (`<<`, `>>`, `>>>`, `<>`)
- cfscript: `abstract`, `final`, `interface`, `property` and `required` keywords
- cfscript: colons in switch cases, struct pairs, slices, labels and namespaced component attributes
- cfscript: `queryExecute` builtin, regex pattern/flag scopes, docblock comments, destructured property names
- cfquery: quote delimiters on quoted values; backtick- and bracket-quoted identifiers
- cfquery: `cfoutput`/`cfreturn` tag delimiters and spread operators
- cfml: `#var#` hash delimiters in tag bodies, `cfsavecontent` tag delimiters, CDATA sections
- cfml and cfquery: `<=`, `>=`, `<>`, `<<`, `>>` and `>>>` operators
- All three: destructured property names; `default`/`in` keywords in cfquery
- cfquery: CFML scopes (`ARGUMENTS`, `SESSION`, `FORM`, `CGI`, ...) and Lucee built-in
  functions, neither of which it had at all
- cfml: built-in function list was 166 functions behind cfscript's
- cfml: `access_type` (`public`/`private`/`remote`) used a capture name Zed does not
  style, so it rendered unstyled
- cfscript: removed the `target` keyword, which no longer exists in the grammar

## [0.2.23]

- Update tree-sitter-grammar and .scm files

## [0.2.22]

- Update `tree-sitter-cfml` grammar

## [0.2.21]

### Added

- Text objects (`textobjects.scm`) for Vim-style selection in all languages
- Scope overrides (`overrides.scm`) to suppress autocomplete in comments and strings
- `cargo xtask lint` standalone command
- `--dry-run` flag for `cargo xtask release`
- CI workflow to create GitHub Release with changelog notes on tag push
- Old LSP version cleanup after downloading a new version

### Changed

- Refined indentation rules for cfscript and cfml
- Release command now checks for uncommitted changes, existing tags, version ordering, and remote sync
- Release command prompts for confirmation before proceeding

### Fixed

- Clippy lint warnings in `src/lib.rs`

## [0.2.20]

- Update tree-sitter-cfml grammar
- Update folding and indentation

## [0.2.19]

- Update to latest grammars

## [0.2.18]

### Added

- `cargo xtask release` command with changelog promotion
- `cargo xtask update-grammar` command

### Changed

- Update tree-sitter-cfml grammar

## [0.2.17]

### Changed

- Updated tree-sitter-cfml grammar

## [0.2.16]

### Changed

- Updated tree-sitter-cfml grammar
