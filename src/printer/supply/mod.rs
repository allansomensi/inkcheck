pub mod drum;
pub mod fuser;
pub mod reservoir;
pub mod toner;

/// Categorizes the different types of replaceable printer consumables.
pub enum PrinterSupply {
    Toner,
    Drum,
    Fuser,
    Reservoir,
}

impl std::fmt::Display for PrinterSupply {
    /// Formats the supply type as a human-readable string.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Toner => write!(f, "Toner"),
            Self::Drum => write!(f, "Drum"),
            Self::Fuser => write!(f, "Fuser"),
            Self::Reservoir => write!(f, "Reservoir"),
        }
    }
}

/// Defines a common interface for calculating the remaining life percentage of a supply component.
///
/// Implementors should use their internal current and maximum levels to update their percentage field.
pub trait CalculateLevel {
    fn calculate_level_percent(&mut self);
}

/// Computes the remaining percentage of a supply from its current and maximum levels.
///
/// The Printer MIB (RFC 3805) uses negative values as markers: `-1` (other), `-2` (unknown)
/// and `-3` (some supply remains). Those, as well as a non-positive maximum, yield `None`.
/// The result is clamped to `0..=100` to cope with devices reporting a level above the maximum.
pub fn level_percent(level: i64, max_level: i64) -> Option<i64> {
    if level < 0 || max_level <= 0 {
        return None;
    }

    let percent = level.saturating_mul(100) / max_level;
    Some(percent.clamp(0, 100))
}

#[cfg(test)]
mod tests {
    use super::level_percent;

    #[test]
    fn regular_levels() {
        assert_eq!(level_percent(50, 100), Some(50));
        assert_eq!(level_percent(0, 100), Some(0));
        assert_eq!(level_percent(40, 50), Some(80));
    }

    #[test]
    fn printer_mib_markers_are_unknown() {
        assert_eq!(level_percent(-1, 100), None);
        assert_eq!(level_percent(-2, 100), None);
        assert_eq!(level_percent(-3, 100), None);
        assert_eq!(level_percent(50, -2), None);
        assert_eq!(level_percent(50, 0), None);
    }

    #[test]
    fn clamped_to_100() {
        assert_eq!(level_percent(150, 100), Some(100));
        assert_eq!(level_percent(i64::MAX, 1), Some(100));
    }
}
