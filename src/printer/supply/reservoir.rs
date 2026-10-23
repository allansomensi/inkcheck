use crate::printer::supply::{CalculateLevel, level_percent};
use serde::Serialize;

/// Represents a waste toner container or ink reservoir.
///
/// Tracks the current fill level against its maximum capacity to monitor when the
/// container needs to be emptied or replaced.
#[derive(Debug, Clone, Serialize)]
pub struct Reservoir {
    pub level: i64,
    pub max_level: i64,
    pub level_percent: Option<i64>,
}

impl Reservoir {
    /// Creates a new [`Reservoir`] instance.
    pub fn new(level: i64, max_level: i64, level_percent: Option<i64>) -> Self {
        Self {
            level,
            max_level,
            level_percent,
        }
    }
}

impl CalculateLevel for Option<Reservoir> {
    /// Computes the fill percentage based on current and maximum levels.
    ///
    /// Unknown or invalid levels (see [`level_percent`]) result in `None`.
    fn calculate_level_percent(&mut self) {
        if let Some(reservoir) = self {
            reservoir.level_percent = level_percent(reservoir.level, reservoir.max_level);
        }
    }
}
