//! Config file and token resolution for monday_cli.
//! Config path: `{config_dir}/monday_cli/config.toml` (e.g. ~/.config/monday_cli/config.toml).

use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const CONFIG_DIR_NAME: &str = "monday_cli";
const CONFIG_FILE_NAME: &str = "config.toml";

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub api_token: Option<String>,
}

impl Config {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join(CONFIG_DIR_NAME).join(CONFIG_FILE_NAME))
    }

    /// Load config from the standard path. Returns default Config if file is missing or invalid.
    pub fn load() -> Config {
        let path = match Self::config_path() {
            Some(p) => p,
            None => return Config::default(),
        };
        let contents = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(_) => return Config::default(),
        };
        toml::from_str(&contents).unwrap_or_default()
    }

    /// Save api_token to config file. Creates directory if needed.
    /// On Unix, sets file mode to 0o600 (owner read/write only).
    pub fn save_token(api_token: &str) -> Result<PathBuf> {
        let path = Self::config_path().context("could not determine config directory")?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).context("failed to create config directory")?;
        }
        let config = Config {
            api_token: Some(api_token.to_string()),
        };
        let toml = toml::to_string_pretty(&config).context("failed to serialize config")?;
        let mut f = fs::File::create(&path).context("failed to create config file")?;
        f.write_all(toml.as_bytes())
            .context("failed to write config file")?;
        f.sync_all().context("failed to sync config file")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = f.metadata().context("failed to read config file metadata")?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&path, perms).context("failed to set config file permissions")?;
        }
        Ok(path)
    }

    /// Return the API token from this config, if set.
    pub fn api_token(&self) -> Option<&str> {
        self.api_token.as_deref().filter(|s| !s.is_empty())
    }
}

/// Resolve API token: from optional cli_token, then env MONDAY_API_TOKEN, then config file.
/// Returns an error if no token is found.
pub fn resolve_token(cli_token: Option<&str>) -> Result<String> {
    if let Some(t) = cli_token {
        let t = t.trim();
        if !t.is_empty() {
            return Ok(t.to_string());
        }
    }
    if let Ok(t) = std::env::var("MONDAY_API_TOKEN") {
        let t = t.trim();
        if !t.is_empty() {
            return Ok(t.to_string());
        }
    }
    let config = Config::load();
    if let Some(t) = config.api_token() {
        return Ok(t.to_owned());
    }
    anyhow::bail!(
        "No Monday.com API token found. Set MONDAY_API_TOKEN, use --token, or run 'monday auth' to save a token to config."
    )
}
