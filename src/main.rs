mod cli;
mod config;
mod driver;
mod error;
mod printer;
mod snmp;
mod utils;

use clap::{CommandFactory, FromArgMatches};
use cli::args::Args;
use colored::Colorize;
use error::{AppError, ErrorKind};
use std::process;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("{} {e}", "Error:".red().bold());
        process::exit(1);
    }
}

/// Orchestrates the application flow: configuration loading, argument parsing,
/// and execution of the main logic.
async fn run() -> Result<(), AppError> {
    // The raw matches are kept to know which options were explicitly given, so that
    // they are not overridden by the values stored for an alias.
    let matches = Args::command().get_matches();
    let mut args = Args::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());

    if let Some(cmd) = &args.command {
        match cmd {
            cli::commands::Commands::Scan { timeout } => {
                return printer::scan::run_mdns_scan(*timeout).await;
            }
        }
    }

    if args.init {
        let path = config::Config::create_default_template()?;

        println!("✅ Configuration file created at: {}", path.display());
        println!("   Edit it to add your printers, then run: inkcheck <ALIAS>");
        return Ok(());
    }

    let host_input = args.host.clone().ok_or_else(|| {
        AppError::new(ErrorKind::Cli(
            "No printer specified. Usage: inkcheck <HOST|ALIAS> [OPTIONS] \
             (or 'inkcheck --help' for more information)"
                .to_string(),
        ))
    })?;

    // A broken configuration file must not prevent querying a printer directly,
    // but the user has to know why their aliases are not being picked up.
    let inventory = config::Config::load().unwrap_or_else(|e| {
        eprintln!("{} {e}", "Warning:".yellow().bold());
        config::Config::default()
    });

    if let Some(saved_printer) = inventory.find_by_alias(&host_input) {
        // Status messages go to stderr to keep JSON/CSV output on stdout parseable.
        eprintln!(
            "📂 Loading saved configuration for: '{}'",
            saved_printer.alias
        );
        config::apply_config_to_args(&mut args, saved_printer, &matches);
    }

    let host = args.host.as_deref().unwrap_or(&host_input);
    let ip = cli::resolve_host(host, args.port).await?;

    let params = cli::AppParams {
        app: cli::CliParams {
            theme: args.theme,
            output: args.output.clone(),
        },
        snmp: snmp::SnmpClientParams::from_args(&args, ip),
    };

    let printer = snmp::get_printer_values(&params.snmp).await?;

    cli::display::show_printer_values(
        printer,
        params.snmp.extra_supplies,
        params.snmp.metrics,
        &params.app.theme,
        &params.app.output,
    );

    Ok(())
}
