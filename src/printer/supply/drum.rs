use crate::printer::supply::{CalculateLevel, level_percent};
use serde::Serialize;

/// Represents a single imaging drum unit, tracking its current usage and maximum capacity.
#[derive(Debug, Clone, Serialize)]
pub struct Drum {
    pub level: i64,
    pub max_level: i64,
    pub level_percent: Option<i64>,
}

impl Drum {
    /// Creates a new [`Drum`] instance.
    pub fn new(level: i64, max_level: i64, level_percent: Option<i64>) -> Self {
        Self {
            level,
            max_level,
            level_percent,
        }
    }
}

/// Aggregates the imaging drums for standard CMYK colors.
///
/// Each slot is optional to support monochrome printers or devices where specific color data is unavailable.
#[derive(Debug, Default, Clone, Serialize)]
pub struct Drums {
    pub black_drum: Option<Drum>,
    pub cyan_drum: Option<Drum>,
    pub magenta_drum: Option<Drum>,
    pub yellow_drum: Option<Drum>,
}

impl CalculateLevel for Option<Drum> {
    /// Computes the remaining life percentage based on current and maximum levels.
    ///
    /// Unknown or invalid levels (see [`level_percent`]) result in `None`.
    fn calculate_level_percent(&mut self) {
        if let Some(drum) = self {
            drum.level_percent = level_percent(drum.level, drum.max_level);
        }
    }
}
