use super::theme::CliTheme;
use colored::{Color, Colorize};
use unicode_width::UnicodeWidthStr;

/// Width of the bar, in terminal columns.
const BAR_WIDTH: usize = 25;

/// Supplies at or below this percentage are highlighted as critical.
const CRITICAL_LEVEL: u8 = 10;

/// Supplies at or below this percentage are highlighted as low.
const LOW_LEVEL: u8 = 25;

/// Builds the bar itself from the theme characters.
///
/// The first character is used for the filled part, the last one for the empty part and
/// any characters in between represent a partially filled cell (from fullest to emptiest),
/// mirroring the semantics of `indicatif`'s `progress_chars`.
fn render_bar(level: u8, chars: &[&str]) -> String {
    let char_width = chars.first().map_or(1, |c| c.width().max(1));
    let cells = BAR_WIDTH / char_width;
    let fill = f32::from(level.min(100)) / 100.0 * cells as f32;
    let full = fill as usize;

    let intermediate = chars.len().saturating_sub(2);
    let head = if fill > 0.0 && full < cells && intermediate > 0 {
        Some(intermediate - ((fill.fract() * intermediate as f32) as usize).min(intermediate - 1))
    } else {
        None
    };

    let empty = cells - full - usize::from(head.is_some());

    let mut bar = chars[0].repeat(full);
    if let Some(index) = head {
        bar.push_str(chars[index]);
    }
    bar.push_str(&chars[chars.len() - 1].repeat(empty));
    bar
}

/// Prints a static bar to standard output representing a specific percentage level.
///
/// The bar is customized with a label, colors, and a character theme. The percentage is
/// highlighted when the supply is running low.
pub fn show_progress(
    label: &str,
    label_color: Color,
    level: u8,
    bar_color: Color,
    theme: CliTheme,
) {
    let chars: Vec<String> = theme.chars().chars().map(String::from).collect();
    let chars: Vec<&str> = chars.iter().map(String::as_str).collect();

    let level = level.min(100);
    let bar = render_bar(level, &chars);
    let percent = format!("{level:>3}%");
    let percent = match level {
        l if l <= CRITICAL_LEVEL => percent.red().bold(),
        l if l <= LOW_LEVEL => percent.yellow().bold(),
        _ => percent.normal(),
    };

    println!(
        "{} [{}] {percent}",
        format!("{label:>12}").color(label_color).bold(),
        bar.color(bar_color)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_width::UnicodeWidthStr;

    fn chars(theme: CliTheme) -> Vec<String> {
        theme.chars().chars().map(String::from).collect()
    }

    fn bar(level: u8, theme: CliTheme) -> String {
        let owned = chars(theme);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        render_bar(level, &refs)
    }

    #[test]
    fn bar_has_constant_width() {
        for theme in [
            CliTheme::Solid,
            CliTheme::Blocks,
            CliTheme::Shades,
            CliTheme::Emoji,
            CliTheme::Moon,
        ] {
            for level in [0, 1, 33, 50, 99, 100] {
                let width = bar(level, theme).width();
                assert!(
                    (BAR_WIDTH - 1..=BAR_WIDTH).contains(&width),
                    "{theme} at {level}% has width {width}"
                );
            }
        }
    }

    #[test]
    fn bar_extremes() {
        assert_eq!(bar(100, CliTheme::Vintage), "#".repeat(BAR_WIDTH));
        assert_eq!(bar(0, CliTheme::Vintage), "-".repeat(BAR_WIDTH));
    }
}
