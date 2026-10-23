use crate::{
    cli::output::OutputFormat,
    error::{AppError, ErrorKind},
    snmp::SnmpClientParams,
};
use std::net::IpAddr;
use theme::CliTheme;

pub mod args;
pub mod commands;
pub mod display;
mod output;
pub mod progress;
mod theme;

/// Structure that holds general parameters for the application.
///
/// This structure groups together the settings related to the application configuration,
/// including CLI and SNMP settings.
pub struct AppParams {
    pub app: CliParams,
    pub snmp: SnmpClientParams,
}

/// Structure that holds parameters for the command-line interface (CLI).
///
/// This structure defines the settings specific to the CLI, such as the theme to be used.
pub struct CliParams {
    pub theme: CliTheme,
    pub output: OutputFormat,
}

/// Resolves a host (IPv4/IPv6 literal or hostname) to an IP address.
///
/// IPv4 addresses are preferred when a hostname resolves to both families, since
/// SNMP agents on printers are far more commonly reachable over IPv4.
pub async fn resolve_host(host: &str, port: u16) -> Result<IpAddr, AppError> {
    // Accept bracketed IPv6 literals such as `[fe80::1]` as well.
    let literal = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = literal.parse::<IpAddr>() {
        return Ok(ip);
    }

    let addrs: Vec<IpAddr> = tokio::net::lookup_host((host, port))
        .await
        .map_err(|_| AppError::new(ErrorKind::DnsResolution(host.to_string())))?
        .map(|addr| addr.ip())
        .collect();

    addrs
        .iter()
        .find(|ip| ip.is_ipv4())
        .or_else(|| addrs.first())
        .copied()
        .ok_or_else(|| AppError::new(ErrorKind::DnsResolution(host.to_string())))
}

#[cfg(test)]
mod tests {
    use crate::cli::args::Args;

    #[tokio::test]
    async fn resolve_ip_literals() {
        use super::resolve_host;
        use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

        assert_eq!(
            resolve_host("192.168.1.10", 161).await.unwrap(),
            IpAddr::V4(Ipv4Addr::new(192, 168, 1, 10))
        );
        assert_eq!(
            resolve_host("::1", 161).await.unwrap(),
            IpAddr::V6(Ipv6Addr::LOCALHOST)
        );
        assert_eq!(
            resolve_host("[::1]", 161).await.unwrap(),
            IpAddr::V6(Ipv6Addr::LOCALHOST)
        );
    }

    #[test]
    fn verify_cli() {
        use clap::CommandFactory;
        Args::command().debug_assert();
    }
}
