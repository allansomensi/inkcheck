use crate::{
    cli::{commands::Commands, output::OutputFormat, theme::CliTheme},
    snmp::{
        security::{AuthProtocol, PrivacyProtocol, SecurityLevel},
        version::SnmpVersion,
    },
};
use clap::Parser;
use std::path::PathBuf;

/// Command-line arguments structure.
#[derive(Parser, Debug)]
#[command(
    version,
    about,
    long_about = None,
    after_help = "Examples:\n  \
        inkcheck 192.168.1.10 -e -m\n  \
        inkcheck reception --output json\n  \
        inkcheck scan --timeout 10\n\n\
        Options given on the command line take precedence over the values stored for an alias."
)]
pub struct Args {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// IP address, hostname, or configuration alias of the printer.
    pub host: Option<String>,

    /// Create a configuration file with example printers and print its location.
    #[arg(long, exclusive = true)]
    pub init: bool,

    /// SNMP protocol version.
    #[arg(short = 'v', long, default_value_t = SnmpVersion::V2c, help_heading = "SNMP General")]
    pub snmp_version: SnmpVersion,

    /// SNMP agent UDP port.
    #[arg(
        short = 'p',
        long,
        default_value_t = 161,
        help_heading = "SNMP General"
    )]
    pub port: u16,

    /// Community string.
    #[arg(
        short = 'c',
        long,
        env = "INKCHECK_COMMUNITY",
        hide_env_values = true,
        default_value = "public",
        help_heading = "SNMP v1/v2c"
    )]
    pub community: String,

    /// Security name (username).
    #[arg(short = 'u', long, env = "INKCHECK_USERNAME", help_heading = "SNMPv3")]
    pub username: Option<String>,

    /// Security level.
    #[arg(short = 'l', long, default_value_t = SecurityLevel::default(), help_heading = "SNMPv3")]
    pub security_level: SecurityLevel,

    /// Authentication protocol.
    #[arg(short = 'a', long, default_value_t = AuthProtocol::default(), help_heading = "SNMPv3")]
    pub auth_protocol: AuthProtocol,

    /// Authentication password. Prefer the environment variable to keep it out of shell history.
    #[arg(
        short = 'A',
        long,
        env = "INKCHECK_AUTH_PASSWORD",
        hide_env_values = true,
        help_heading = "SNMPv3"
    )]
    pub auth_password: Option<String>,

    /// Privacy (encryption) protocol.
    #[arg(short = 'x', long, default_value_t = PrivacyProtocol::default(), help_heading = "SNMPv3")]
    pub privacy_protocol: PrivacyProtocol,

    /// Privacy password. Prefer the environment variable to keep it out of shell history.
    #[arg(
        short = 'X',
        long,
        env = "INKCHECK_PRIVACY_PASSWORD",
        hide_env_values = true,
        help_heading = "SNMPv3"
    )]
    pub privacy_password: Option<String>,

    /// Context name.
    #[arg(short = 'n', long, default_value_t = String::new(), help_heading = "SNMPv3")]
    pub context_name: String,

    /// Directory with custom printer OID mappings (JSON). Falls back to the built-in data.
    #[arg(short = 'd', long)]
    pub data_dir: Option<PathBuf>,

    /// Show extra supplies (drums, fuser, waste reservoir) and the serial number.
    #[arg(short = 'e', long)]
    pub extra_supplies: bool,

    /// Show printer usage metrics (page counts).
    #[arg(short = 'm', long)]
    pub metrics: bool,

    /// Timeout in seconds for each SNMP request.
    #[arg(short = 't', long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..))]
    pub timeout: u64,

    /// Number of retries after a request times out.
    #[arg(short = 'r', long, default_value_t = 3)]
    pub retries: u8,

    /// Visual theme for the supply level bars.
    #[arg(long, default_value_t = CliTheme::default())]
    pub theme: CliTheme,

    /// Output format.
    #[arg(short = 'o', long, default_value_t = OutputFormat::default())]
    pub output: OutputFormat,
}
