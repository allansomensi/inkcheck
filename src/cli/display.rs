use crate::{
    cli::{output::OutputFormat, progress::show_progress, theme::CliTheme},
    printer::Printer,
};
use colored::{Color, Colorize};

/// Display the formatted values.
pub fn show_printer_values(
    printer: Printer,
    extra_supplies: bool,
    metrics: bool,
    theme: &CliTheme,
    output: &OutputFormat,
) {
    if let OutputFormat::Json = output {
        match serde_json::to_string_pretty(&printer) {
            Ok(json) => println!("{json}"),
            Err(e) => eprintln!("Error generating JSON output: {e}"),
        }
        return;
    }

    if let OutputFormat::Csv = output {
        render_csv(&printer);
        return;
    }

    // Since Toner, Drum, and Fuser are different structs, we use a macro
    // to access the `.level_percent` field regardless of the specific type.
    // Evaluates to `true` when a line was printed.
    macro_rules! render {
        ($label:literal, $label_color:expr, $target:expr, $bar_color:expr) => {
            match $target.as_ref().and_then(|item| item.level_percent) {
                Some(level) => {
                    let level = u8::try_from(level.clamp(0, 100)).unwrap_or_default();
                    show_progress($label, $label_color, level, $bar_color, *theme);
                    true
                }
                None => false,
            }
        };
    }

    let print_unavailable = || println!("{:>12}", "No data".dimmed());

    // Header
    println!("{} {}", "Printer:".bright_cyan().bold(), printer.name);

    if extra_supplies && let Some(serial) = &printer.serial_number {
        println!("{} {serial}", "Serial:".bright_cyan().bold());
    }
    println!();

    // Toners
    println!("--> {}\n", "Toner:".bright_white().bold());
    let t = &printer.toners;

    let toner_lines = [
        render!("Black", Color::BrightWhite, t.black_toner, Color::White),
        render!("Cyan", Color::BrightCyan, t.cyan_toner, Color::Cyan),
        render!(
            "Magenta",
            Color::BrightMagenta,
            t.magenta_toner,
            Color::Magenta
        ),
        render!("Yellow", Color::BrightYellow, t.yellow_toner, Color::Yellow),
    ];
    if !toner_lines.contains(&true) {
        print_unavailable();
    }

    // Extra Supplies
    if extra_supplies {
        let d = &printer.drums;

        println!("\n\n--> {}\n", "Drum:".bright_white().bold());

        let drum_lines = [
            render!("Black", Color::BrightWhite, d.black_drum, Color::White),
            render!("Cyan", Color::BrightCyan, d.cyan_drum, Color::Cyan),
            render!(
                "Magenta",
                Color::BrightMagenta,
                d.magenta_drum,
                Color::Magenta
            ),
            render!("Yellow", Color::BrightYellow, d.yellow_drum, Color::Yellow),
        ];
        if !drum_lines.contains(&true) {
            print_unavailable();
        }

        // Other parts
        if printer.fuser.is_some() || printer.reservoir.is_some() {
            println!("\n\n--> {}\n", "Other:".bright_white().bold());

            render!("Fuser", Color::White, printer.fuser, Color::White);

            let reservoir_color = printer
                .reservoir
                .as_ref()
                .and_then(|r| r.level_percent)
                .map(|l| if l == 100 { Color::Green } else { Color::Red })
                .unwrap_or(Color::White);

            render!(
                "Reservoir",
                Color::White,
                printer.reservoir,
                reservoir_color
            );
        }
    }

    // Metrics
    if metrics {
        println!("\n\n--> {}\n", "Metrics:".bright_white().bold());

        let m = printer.metrics.unwrap_or_default();
        let mut printed = false;

        for (label, value) in [
            ("Total impressions:", m.total_impressions),
            ("Mono:", m.mono_impressions),
            ("Color:", m.color_impressions),
        ] {
            if let Some(value) = value {
                println!("{} {value} pages", label.bright_cyan().bold());
                printed = true;
            }
        }

        if !printed {
            println!("{}", "Not available for this printer.".dimmed());
        }
    }

    println!();
}

/// Quotes a CSV field, escaping embedded quotes as required by RFC 4180.
fn csv_quote(field: &str) -> String {
    format!("\"{}\"", field.replace('"', "\"\""))
}

/// Formats and prints the printer data as a CSV record to standard output.
///
/// This output includes the printer name, serial number, toner levels,
/// and total impression metrics in a comma-separated format.
fn render_csv(printer: &Printer) {
    let header = "Name,Serial,Black_Toner,Cyan_Toner,Magenta_Toner,Yellow_Toner,Total_Impressions";

    let name = csv_quote(&printer.name);
    let serial = csv_quote(printer.serial_number.as_deref().unwrap_or("N/A"));
    let bt = printer
        .toners
        .black_toner
        .as_ref()
        .and_then(|t| t.level_percent)
        .map(|v| v.to_string())
        .unwrap_or_default();
    let ct = printer
        .toners
        .cyan_toner
        .as_ref()
        .and_then(|t| t.level_percent)
        .map(|v| v.to_string())
        .unwrap_or_default();
    let mt = printer
        .toners
        .magenta_toner
        .as_ref()
        .and_then(|t| t.level_percent)
        .map(|v| v.to_string())
        .unwrap_or_default();
    let yt = printer
        .toners
        .yellow_toner
        .as_ref()
        .and_then(|t| t.level_percent)
        .map(|v| v.to_string())
        .unwrap_or_default();

    let total_impr = printer
        .metrics
        .as_ref()
        .and_then(|m| m.total_impressions)
        .map(|v| v.to_string())
        .unwrap_or_default();

    println!("{header}");
    println!("{name},{serial},{bt},{ct},{mt},{yt},{total_impr}");
}

#[cfg(test)]
mod tests {
    use super::csv_quote;

    #[test]
    fn csv_fields_are_escaped() {
        assert_eq!(csv_quote("Brother MFC"), "\"Brother MFC\"");
        assert_eq!(csv_quote("A \"B\", C"), "\"A \"\"B\"\", C\"");
    }
}
