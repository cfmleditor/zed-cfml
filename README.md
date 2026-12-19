# zed-cfml

CFML language support for [Zed](https://github.com/zed-industries/zed).

## The agent: clif over MCP

The extension registers a context server, `clif`, that runs `clif mcp` in the project's
directory with the clif the language server uses. Zed's agent can then ask about the code
rather than grep for it: unresolved calls, references, how a call resolved, outlines, type
hierarchies, CFML documentation, structure and format checks, and framework routes. Turn it
on in the Agent Panel's settings; its settings go under `context_servers`:

```json
{
  "context_servers": {
    "clif": {
      "settings": { "lint": true, "daemon": true }
    }
  }
}
```

| Setting | Effect |
| --- | --- |
| `lint` | Offer the `lint` tool: CFLint's findings (`--allow-lint`) |
| `debug` | Offer the `debug` tool: step-debug a running ColdFusion or Lucee server. It can change the server's state: turn it on only for one you may debug (`--allow-debug`) |
| `db` | A code map built by `clif graph --db`, for the map tools (callers, callees, impact) |
| `watch` | Keep that map in step with the files on disk |
| `tools` | Comma-separated tools to offer, or `slim` |
| `daemon` | Share the language server's index, unsaved edits included, when it runs as a daemon (default `true`; falls back to its own index) |

`"command": {"path": …, "arguments": […]}` in the same block runs another clif, or other
arguments, instead.

## Commands

clif's commands are reached two ways. Code actions (`cmd-.`) offer them where they apply,
with the server's views (show index entry, mappings and resolvers, server status, reindex,
code map) as `source` actions. With a clif release after 0.9.5, `lsp command selector: toggle` (Zed 1.21+) runs
them too: a command that works on a document, such as `clif.explainCall`,
`clif.showFileIndex` or `clif.goToMatchingTag`, takes the document and line the cursor is in.

## Debugging (Adobe ColdFusion)

The extension registers a debug adapter, `CFML`, that runs `clif debug --dap` (a clif
release that includes `clif debug`). It attaches to an Adobe ColdFusion server running
the JDWP agent; it cannot launch a program. For a project whose `cfmlEngine` is `lucee`,
clif proxies the session to Lucee's own Extension Debugger instead (set `port`, default
10000, and `secret`, its `LUCEE_DAP_SECRET`).

Start ColdFusion with `-agentlib:jdwp=transport=dt_socket,server=y,suspend=n,address=127.0.0.1:5005`
(in `cfusion/bin/jvm.config`), then add to `.zed/debug.json`:

```json
[
  {
    "label": "Attach to ColdFusion",
    "adapter": "CFML",
    "request": "attach",
    "host": "localhost",
    "port": 5005,
    "pathMappings": [{ "remoteRoot": "/app", "localRoot": "$ZED_WORKTREE_ROOT" }]
  }
]
```

`remoteRoot` is the template root as the server sees it. Set `cfmlEngine` in `.clif.json`
to `adobe` (or leave it unset), or `lucee` to debug through Lucee's debugger. Breakpoints
are set in `.cfm`, `.cfc` and `.cfs` buffers. JDWP lets whoever connects run code in the
server: keep it on localhost or behind an SSH tunnel.

## Development

### Updating Grammars

Update the tree-sitter grammar revisions in `extension.toml` to the latest tagged release:

```bash
cargo xtask update-grammar
```

To use the latest commit on the default branch instead:

```bash
cargo xtask update-grammar --commit
```

### Linting

Run clippy against the wasm target:

```bash
cargo xtask lint
```

### Releasing

Create a release (updates versions, builds, tests, commits, tags, and pushes):

```bash
cargo xtask release 0.2.18
```

## License

[MIT](LICENSE)
