use zed_extension_api as zed;

const SERVER_PATH: &str = "clif";
/// The server's name before it was clif. Never run or downloaded any more;
/// only used to delete copies an older version of the extension downloaded.
const LEGACY_SERVER_PATH: &str = "cfmleditor-lsp";
/// The debug adapter's name: the key under `[debug_adapters]` in extension.toml,
/// and the `adapter` of a `.zed/debug.json` entry.
const DEBUG_ADAPTER: &str = "CFML";
const GITHUB_REPO: &str = "cfmleditor/clif";
const LSP_VERSION: &str = "latest";

struct CfmlExtension {
    cached_binary_path: Option<String>,
}

impl CfmlExtension {
    /// The clif binary: the cached copy, else one on PATH, else the release asset
    /// for this platform, downloaded. `language_server_id` is where the download's
    /// progress is shown; the debug adapter has no such place and passes `None`.
    fn binary_path(
        &mut self,
        language_server_id: Option<&zed::LanguageServerId>,
        worktree: &zed::Worktree,
    ) -> zed::Result<String> {
        if let Some(path) = &self.cached_binary_path
            && std::fs::metadata(path).is_ok_and(|m| m.is_file())
        {
            return Ok(path.clone());
        }

        if let Some(path) = worktree.which(SERVER_PATH) {
            return Ok(path);
        }

        if let Some(id) = language_server_id {
            zed::set_language_server_installation_status(
                id,
                &zed::LanguageServerInstallationStatus::CheckingForUpdate,
            );
        }

        let release = if LSP_VERSION == "latest" {
            zed::latest_github_release(
                GITHUB_REPO,
                zed::GithubReleaseOptions {
                    require_assets: true,
                    pre_release: false,
                },
            )
        } else {
            zed::github_release_by_tag_name(GITHUB_REPO, LSP_VERSION)
        }
        .map_err(|e| format!("failed to fetch release: {e}"))?;

        let (os, arch) = zed::current_platform();
        let os_str = match os {
            zed::Os::Mac => "darwin",
            zed::Os::Linux => "linux",
            zed::Os::Windows => "windows",
        };
        let arch_str = match arch {
            zed::Architecture::Aarch64 => "arm64",
            zed::Architecture::X8664 => "amd64",
            zed::Architecture::X86 => "386",
        };

        let ext = if os == zed::Os::Windows {
            "zip"
        } else {
            "tar.gz"
        };
        let asset_name = format!("{SERVER_PATH}-{os_str}-{arch_str}.{ext}");
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == asset_name)
            .ok_or_else(|| format!("no asset found matching {asset_name}"))?;

        let version_dir = format!("{SERVER_PATH}-{}", release.version);
        let binary_name = if os == zed::Os::Windows {
            format!("{SERVER_PATH}.exe")
        } else {
            SERVER_PATH.to_string()
        };
        let binary_path = format!("{version_dir}/{binary_name}");

        if !std::fs::metadata(&binary_path).is_ok_and(|m| m.is_file()) {
            if let Some(id) = language_server_id {
                zed::set_language_server_installation_status(
                    id,
                    &zed::LanguageServerInstallationStatus::Downloading,
                );
            }

            let file_type = if os == zed::Os::Windows {
                zed::DownloadedFileType::Zip
            } else {
                zed::DownloadedFileType::GzipTar
            };

            zed::download_file(&asset.download_url, &version_dir, file_type)
                .map_err(|e| format!("failed to download: {e}"))?;

            zed::make_file_executable(&binary_path)
                .map_err(|e| format!("failed to make executable: {e}"))?;

            // Clean up old version directories, ignoring errors
            if let Ok(entries) = std::fs::read_dir(".") {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    let stale = name.starts_with(&format!("{LEGACY_SERVER_PATH}-"))
                        || (name.starts_with(&format!("{SERVER_PATH}-"))
                            && name.as_ref() != version_dir);
                    if stale && path.is_dir() && !path.is_symlink() {
                        let _ = std::fs::remove_dir_all(&path);
                    }
                }
            }
        }

        self.cached_binary_path = Some(binary_path.clone());
        Ok(binary_path)
    }
}

impl zed::Extension for CfmlExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        Ok(zed::Command {
            command: self.binary_path(Some(language_server_id), worktree)?,
            args: vec![],
            env: Default::default(),
        })
    }

    /// The debugger is `clif debug --dap`, spoken to over stdio (no `connection`),
    /// run from the worktree so the project's `.clif.json` (`cfmlEngine`) applies.
    /// It is a separate process from the language server.
    fn get_dap_binary(
        &mut self,
        adapter_name: String,
        config: zed::DebugTaskDefinition,
        user_provided_debug_adapter_path: Option<String>,
        worktree: &zed::Worktree,
    ) -> Result<zed::DebugAdapterBinary, String> {
        if adapter_name != DEBUG_ADAPTER {
            return Err(format!("unknown debug adapter {adapter_name:?}"));
        }

        let command = match user_provided_debug_adapter_path {
            Some(path) => path,
            None => absolute(self.binary_path(None, worktree)?),
        };

        let mut arguments = vec!["debug".to_string(), "--dap".to_string()];
        if let Some(engine) = engine_arg(&config.config) {
            arguments.extend(["--engine".to_string(), engine]);
        }
        if let Some(connect) = connect_arg(&config.config) {
            arguments.extend(["--connect".to_string(), connect]);
        }

        Ok(zed::DebugAdapterBinary {
            command: Some(command),
            arguments,
            envs: vec![],
            cwd: Some(worktree.root_path()),
            connection: None,
            request_args: zed::StartDebuggingRequestArguments {
                configuration: config.config,
                request: zed::StartDebuggingRequestArgumentsRequest::Attach,
            },
        })
    }

    /// Always an attach: the ColdFusion server is already running.
    fn dap_request_kind(
        &mut self,
        _adapter_name: String,
        config: zed::serde_json::Value,
    ) -> Result<zed::StartDebuggingRequestArgumentsRequest, String> {
        match config.get("request").and_then(|r| r.as_str()) {
            None | Some("attach") => Ok(zed::StartDebuggingRequestArgumentsRequest::Attach),
            Some(other) => Err(format!(
                "CFML debugging attaches to a running Adobe ColdFusion server; \"request\": {other:?} is not supported"
            )),
        }
    }

    /// The "new session" form asks for a program to launch; there is none, so
    /// only an attach is turned into a scenario.
    fn dap_config_to_scenario(
        &mut self,
        config: zed::DebugConfig,
    ) -> Result<zed::DebugScenario, String> {
        match config.request {
            zed::DebugRequest::Attach(_) => Ok(zed::DebugScenario {
                label: config.label,
                adapter: config.adapter,
                build: None,
                config: zed::serde_json::json!({
                    "request": "attach",
                    "host": "localhost",
                    "port": 5005,
                    "pathMappings": [{ "remoteRoot": "/app", "localRoot": "$ZED_WORKTREE_ROOT" }],
                })
                .to_string(),
                tcp_connection: None,
            }),
            zed::DebugRequest::Launch(_) => Err(
                "CFML debugging attaches to a running Adobe ColdFusion server; there is no program to launch"
                    .to_string(),
            ),
        }
    }
}

/// `cfmlEngine` override from the debug configuration, when set. Passing it as
/// `--engine` lets `clif debug --dap` choose Adobe vs Lucee proxy at startup.
fn engine_arg(config: &str) -> Option<String> {
    let v: zed::serde_json::Value = zed::serde_json::from_str(config).ok()?;
    let engine = v.get("cfmlEngine").and_then(|e| e.as_str())?.trim();
    if engine.is_empty() {
        return None;
    }
    Some(engine.to_string())
}

/// `host:port` from the debug configuration, when it names either. clif uses it
/// to reach Lucee's own debugger (it proxies that, for a project whose
/// `cfmlEngine` is `lucee`) and ignores it for Adobe ColdFusion, whose attach
/// request carries both.
fn connect_arg(config: &str) -> Option<String> {
    let v: zed::serde_json::Value = zed::serde_json::from_str(config).ok()?;
    let host = v
        .get("host")
        .and_then(|h| h.as_str())
        .map(str::trim)
        .filter(|h| !h.is_empty())
        .or_else(|| {
            v.get("hostName")
                .and_then(|h| h.as_str())
                .map(str::trim)
                .filter(|h| !h.is_empty())
        });
    let port = v
        .get("port")
        .and_then(|p| p.as_u64())
        .filter(|&p| (1..=65535).contains(&p));
    if host.is_none() && port.is_none() {
        return None;
    }
    let formatted_host = match host {
        Some(h) if h.contains(':') && !h.starts_with('[') => format!("[{h}]"),
        Some(h) => h.to_string(),
        None => String::new(),
    };
    Some(format!(
        "{formatted_host}:{}",
        port.map(|p| p.to_string()).unwrap_or_default()
    ))
}

/// A path relative to the extension's work directory, made absolute: the debug
/// adapter is spawned from elsewhere, unlike the language server.
///
/// Extensions compile to `wasm32-wasip1`, where `Path::is_absolute` only checks
/// for a leading `/`, so we also recognize Windows drive-letter and UNC paths.
fn is_absolute_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || path.starts_with('\\')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

fn absolute(path: String) -> String {
    if is_absolute_path(&path) {
        return path;
    }

    match std::env::current_dir() {
        Ok(dir) => dir.join(&path).to_string_lossy().into_owned(),
        Err(_) => path,
    }
}

zed::register_extension!(CfmlExtension);

#[cfg(test)]
mod tests {
    use super::{absolute, connect_arg, engine_arg};

    #[test]
    fn connect_arg_leaves_defaults_to_clif() {
        assert_eq!(connect_arg(r#"{"request":"attach"}"#), None);
        assert_eq!(connect_arg("not json"), None);
        assert_eq!(
            connect_arg(r#"{"host":"cf.test","port":10000}"#).as_deref(),
            Some("cf.test:10000")
        );
        assert_eq!(connect_arg(r#"{"port":4000}"#).as_deref(), Some(":4000"));
        assert_eq!(
            connect_arg(r#"{"host":"cf.test"}"#).as_deref(),
            Some("cf.test:")
        );
        assert_eq!(
            connect_arg(r#"{"host":"::1","port":10000}"#).as_deref(),
            Some("[::1]:10000")
        );
        assert_eq!(
            connect_arg(r#"{"hostName":"lucee.local","port":10000}"#).as_deref(),
            Some("lucee.local:10000")
        );
        assert_eq!(connect_arg(r#"{"port":70000}"#), None);
    }

    #[test]
    fn engine_arg_forwards_override() {
        assert_eq!(engine_arg(r#"{"request":"attach"}"#), None);
        assert_eq!(
            engine_arg(r#"{"cfmlEngine":"lucee"}"#).as_deref(),
            Some("lucee")
        );
    }

    #[test]
    fn absolute_preserves_windows_paths() {
        assert_eq!(
            absolute(r"C:\Users\me\bin\clif.exe".to_string()),
            r"C:\Users\me\bin\clif.exe"
        );
        assert_eq!(
            absolute(r"\\server\share\clif.exe".to_string()),
            r"\\server\share\clif.exe"
        );
        assert_eq!(absolute("/usr/local/bin/clif".to_string()), "/usr/local/bin/clif");
    }
}
