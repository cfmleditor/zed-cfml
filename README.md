# zed-cfml

CFML language support for [Zed](https://github.com/zed-industries/zed).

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
