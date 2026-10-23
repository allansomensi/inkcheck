use crate::cli::args::Args;
use crate::error::{AppError, ErrorKind};
use crate::snmp::security::{AuthProtocol, PrivacyProtocol, SecurityLevel};
use crate::snmp::version::SnmpVersion;
use clap::{ArgMatches, ValueEnum, parser::ValueSource};
use serde::{Deserialize, Deserializer};
use std::path::{Path, PathBuf};

const CONFIG_TEMPLATE: &str = include_str!("../../assets/config.template.toml");

/// Represents the main application configuration containing a list of printers.
#[derive(Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    pub printers: Vec<PrinterConfig>,
}

/// Holds network and SNMP configuration details for a single printer.
///
/// Unknown keys are rejected so that typos (e.g. `version` instead of `snmp_version`)
/// are reported instead of being silently ignored.
#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct PrinterConfig {
    pub alias: String,
    pub host: String,
    pub port: Option<u16>,
    #[serde(default, deserialize_with = "deserialize_value_enum")]
    pub snmp_version: Option<SnmpVersion>,
    pub community: Option<String>,
    #[serde(default, deserialize_with = "deserialize_value_enum")]
    pub security_level: Option<SecurityLevel>,
    pub context_name: Option<String>,
    pub username: Option<String>,
    pub auth_password: Option<String>,
    pub privacy_password: Option<String>,
    #[serde(default, deserialize_with = "deserialize_value_enum")]
    pub auth_protocol: Option<AuthProtocol>,
    #[serde(default, deserialize_with = "deserialize_value_enum")]
    pub privacy_protocol: Option<PrivacyProtocol>,
    pub extra_supplies: Option<bool>,
    pub metrics: Option<bool>,
    pub timeout: Option<u64>,
    pub retries: Option<u8>,
}

impl PrinterConfig {
    /// Whether this entry stores any SNMPv3 secret.
    fn has_secrets(&self) -> bool {
        self.auth_password.is_some() || self.privacy_password.is_some()
    }
}

/// Deserializes a case-insensitive string into any clap [`ValueEnum`], reporting the
/// accepted values on failure.
fn deserialize_value_enum<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: ValueEnum,
{
    let Some(raw) = Option::<String>::deserialize(deserializer)? else {
        return Ok(None);
    };

    T::from_str(&raw, true).map(Some).map_err(|_| {
        let accepted: Vec<String> = T::value_variants()
            .iter()
            .filter_map(|v| v.to_possible_value())
            .map(|v| v.get_name().to_string())
            .collect();
        serde::de::Error::custom(format!(
            "invalid value '{raw}', expected one of: {}",
            accepted.join(", ")
        ))
    })
}

impl Config {
    /// Loads the configuration from the system's standard config directory.
    ///
    /// A missing file yields an empty configuration.
    pub fn load() -> Result<Self, AppError> {
        let path = get_config_path();
        if !path.exists() {
            return Ok(Config::default());
        }

        let content = std::fs::read_to_string(&path).map_err(|e| {
            AppError::new(ErrorKind::Config(format!(
                "failed to read '{}': {e}",
                path.display()
            )))
        })?;

        let config: Config = toml::from_str(&content).map_err(|e| {
            AppError::new(ErrorKind::Config(format!(
                "invalid file '{}': {e}",
                path.display()
            )))
        })?;

        if config.printers.iter().any(PrinterConfig::has_secrets) {
            warn_if_world_readable(&path);
        }

        Ok(config)
    }

    /// Finds a printer configuration by its alias.
    pub fn find_by_alias(&self, target: &str) -> Option<&PrinterConfig> {
        self.printers.iter().find(|p| p.alias == target)
    }

    /// Creates a default configuration file if it does not exist.
    ///
    /// On Unix the file is created with `0600` permissions, as it is meant to hold
    /// SNMP credentials.
    pub fn create_default_template() -> Result<PathBuf, AppError> {
        use std::io::Write;

        let path = get_config_path();

        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let mut options = std::fs::OpenOptions::new();
        // `create_new` fails atomically if the file already exists, so an existing
        // configuration is never overwritten.
        options.write(true).create_new(true);

        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        let mut file = options.open(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                AppError::new(ErrorKind::Config(format!(
                    "a configuration file already exists at '{}'",
                    path.display()
                )))
            } else {
                AppError::from(e)
            }
        })?;

        file.write_all(CONFIG_TEMPLATE.as_bytes())?;

        Ok(path)
    }
}

/// Prints a warning when a configuration file holding secrets can be read by other users.
#[cfg(unix)]
fn warn_if_world_readable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;

    if let Ok(metadata) = std::fs::metadata(path)
        && metadata.permissions().mode() & 0o077 != 0
    {
        eprintln!(
            "Warning: '{}' contains SNMP passwords but is readable by other users. \
             Consider running: chmod 600 '{}'",
            path.display(),
            path.display()
        );
    }
}

#[cfg(not(unix))]
fn warn_if_world_readable(_path: &Path) {}

/// Applies the configuration from the TOML file into the CLI Args struct.
///
/// Values explicitly given on the command line (or through environment variables) always
/// take precedence; the stored configuration only replaces built-in defaults.
pub fn apply_config_to_args(args: &mut Args, config: &PrinterConfig, matches: &ArgMatches) {
    let is_default = |id: &str| {
        !matches!(
            matches.value_source(id),
            Some(ValueSource::CommandLine | ValueSource::EnvVariable)
        )
    };

    macro_rules! apply {
        ($field:ident) => {
            if let Some(value) = &config.$field
                && is_default(stringify!($field))
            {
                args.$field = value.clone().into();
            }
        };
    }

    // Host is required in the config
    args.host = Some(config.host.clone());

    apply!(port);
    apply!(snmp_version);
    apply!(community);
    apply!(security_level);
    apply!(username);
    apply!(context_name);
    apply!(auth_password);
    apply!(privacy_password);
    apply!(auth_protocol);
    apply!(privacy_protocol);
    apply!(extra_supplies);
    apply!(metrics);
    apply!(timeout);
    apply!(retries);
}

/// Resolves the configuration path based on the OS standard.
pub fn get_config_path() -> PathBuf {
    use directories::ProjectDirs;

    // Windows: %APPDATA%\allansomensi\inkcheck\config\inkcheck.toml
    // Linux: ~/.config/inkcheck/inkcheck.toml
    // macOS: ~/Library/Application Support/com.allansomensi.inkcheck/inkcheck.toml
    if let Some(proj_dirs) = ProjectDirs::from("com", "allansomensi", "inkcheck") {
        return proj_dirs.config_dir().join("inkcheck.toml");
    }

    // Fallback to current directory
    PathBuf::from("inkcheck.toml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, FromArgMatches};

    fn parse(argv: &[&str]) -> (Args, ArgMatches) {
        let matches = Args::command().get_matches_from(argv);
        let args = Args::from_arg_matches(&matches).unwrap();
        (args, matches)
    }

    fn sample_printer() -> PrinterConfig {
        toml::from_str(
            r#"
            alias = "office"
            host = "10.0.0.1"
            port = 1161
            snmp_version = "V3"
            timeout = 9
            metrics = true
            "#,
        )
        .unwrap()
    }

    #[test]
    fn template_is_valid() {
        let config: Config = toml::from_str(CONFIG_TEMPLATE).unwrap();
        assert!(!config.printers.is_empty());
    }

    #[test]
    fn config_overrides_defaults() {
        let (mut args, matches) = parse(&["inkcheck", "office"]);
        apply_config_to_args(&mut args, &sample_printer(), &matches);

        assert_eq!(args.host.as_deref(), Some("10.0.0.1"));
        assert_eq!(args.port, 1161);
        assert!(matches!(args.snmp_version, SnmpVersion::V3));
        assert_eq!(args.timeout, 9);
        assert!(args.metrics);
    }

    #[test]
    fn command_line_overrides_config() {
        let (mut args, matches) = parse(&["inkcheck", "office", "-t", "2", "-p", "161"]);
        apply_config_to_args(&mut args, &sample_printer(), &matches);

        assert_eq!(args.timeout, 2);
        assert_eq!(args.port, 161);
        assert!(matches!(args.snmp_version, SnmpVersion::V3));
    }

    #[test]
    fn invalid_enum_value_is_rejected() {
        let err = toml::from_str::<PrinterConfig>(
            r#"
            alias = "a"
            host = "h"
            snmp_version = "v4"
            "#,
        )
        .unwrap_err();
        assert!(err.to_string().contains("expected one of"));
    }

    #[test]
    fn unknown_key_is_rejected() {
        let result = toml::from_str::<PrinterConfig>(
            r#"
            alias = "a"
            host = "h"
            version = "v2c"
            "#,
        );
        assert!(result.is_err());
    }
}
