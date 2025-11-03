//! purpose: load and validate settings from .depinsight.toml files
//! params: none, this is a module
//! args: none
//! raise: none
//! returns: config structures

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// purpose: all the settings someone can put in .depinsight.toml
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub audit: AuditConfig,
    #[serde(default)]
    pub license: LicenseConfig,
    #[serde(default)]
    pub online: OnlineConfig,
}

/// purpose: settings for how to show output to the user
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    pub color: bool,
    pub max_heavy: usize,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            color: true,
            max_heavy: 10,
        }
    }
}

/// purpose: settings for security auditing
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuditConfig {
    #[serde(default)]
    pub fetch: bool,
}

/// purpose: settings for what licenses are allowed or not
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LicenseConfig {
    #[serde(default)]
    pub deny: Vec<String>,
    #[serde(default)]
    pub warn: Vec<String>,
}

/// purpose: settings for online features like checking crates.io
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineConfig {
    pub crates_io: bool,
    pub rate_limit_per_min: usize,
}

impl Default for OnlineConfig {
    fn default() -> Self {
        Self {
            crates_io: false,
            rate_limit_per_min: 10,
        }
    }
}

impl Config {
    /// purpose: try to load config from a file
    /// params: path -> where the .depinsight.toml file is
    /// args: none
    /// raise: error if file doesn't exist or has bad toml
    /// returns: the config we loaded
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&contents)
            .with_context(|| format!("failed to parse config file: {}", path.display()))?;

        Ok(config)
    }

    /// purpose: try to find and load config from common locations
    /// params: project_root -> where the rust project lives
    /// args: none
    /// raise: none, returns default if no config found
    /// returns: config from file or defaults
    pub fn discover<P: AsRef<Path>>(project_root: P) -> Self {
        let project_root = project_root.as_ref();

        // try ./.depinsight.toml first
        let local_config = project_root.join(".depinsight.toml");
        if local_config.exists() {
            if let Ok(config) = Self::load(&local_config) {
                tracing::debug!("loaded config from {}", local_config.display());
                return config;
            }
        }

        // fall back to defaults
        tracing::debug!("using default config");
        Config::default()
    }

    /// purpose: check if the config file has any problems
    /// params: path -> where the config file is
    /// args: none
    /// raise: error if file is bad
    /// returns: list of warnings for unknown keys and invalid values
    pub fn validate<P: AsRef<Path>>(path: P) -> Result<Vec<String>> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("failed to read config file: {}", path.display()))?;

        // try parsing first
        let config: Config = toml::from_str(&contents)
            .with_context(|| format!("invalid toml in config file: {}", path.display()))?;

        let mut warnings = vec![];

        // Parse raw TOML to detect unknown keys
        let raw: toml::Value = toml::from_str(&contents)
            .with_context(|| format!("failed to parse toml: {}", path.display()))?;

        if let toml::Value::Table(table) = raw {
            let known_sections = ["output", "audit", "license", "online"];
            for key in table.keys() {
                if !known_sections.contains(&key.as_str()) {
                    warnings.push(format!("unknown section: [{}]", key));
                }
            }

            // Validate output section
            if let Some(toml::Value::Table(output)) = table.get("output") {
                let known_output_keys = ["color", "max_heavy"];
                for key in output.keys() {
                    if !known_output_keys.contains(&key.as_str()) {
                        warnings.push(format!("unknown key in [output]: {}", key));
                    }
                }
            }

            // Validate audit section
            if let Some(toml::Value::Table(audit)) = table.get("audit") {
                let known_audit_keys = ["fetch"];
                for key in audit.keys() {
                    if !known_audit_keys.contains(&key.as_str()) {
                        warnings.push(format!("unknown key in [audit]: {}", key));
                    }
                }
            }

            // Validate license section
            if let Some(toml::Value::Table(license)) = table.get("license") {
                let known_license_keys = ["deny", "warn"];
                for key in license.keys() {
                    if !known_license_keys.contains(&key.as_str()) {
                        warnings.push(format!("unknown key in [license]: {}", key));
                    }
                }
            }

            // Validate online section
            if let Some(toml::Value::Table(online)) = table.get("online") {
                let known_online_keys = ["crates_io", "rate_limit_per_min"];
                for key in online.keys() {
                    if !known_online_keys.contains(&key.as_str()) {
                        warnings.push(format!("unknown key in [online]: {}", key));
                    }
                }
            }
        }

        // Validate value ranges
        if config.output.max_heavy == 0 {
            warnings.push("output.max_heavy should be > 0".to_string());
        }

        if config.online.rate_limit_per_min == 0 {
            warnings.push("online.rate_limit_per_min should be > 0".to_string());
        }

        Ok(warnings)
    }
}
