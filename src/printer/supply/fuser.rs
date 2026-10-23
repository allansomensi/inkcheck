use crate::printer::supply::{CalculateLevel, level_percent};
use serde::Serialize;

/// Represents the printer's fuser unit, responsible for bonding toner to paper.
///
/// Tracks the current usage level and maximum capacity to determine the remaining lifespan.
#[derive(Debug, Clone, Serialize)]
pub struct Fuser {
    pub level: i64,
    pub max_level: i64,
    pub level_percent: Option<i64>,
}

impl Fuser {
    /// Creates a new [`Fuser`] instance.
    pub fn new(level: i64, max_level: i64, level_percent: Option<i64>) -> Self {
        Self {
            level,
            max_level,
            level_percent,
        }
    }
}

impl CalculateLevel for Option<Fuser> {
    /// Computes the remaining life percentage based on current and maximum levels.
    ///
    /// Unknown or invalid levels (see [`level_percent`]) result in `None`.
    fn calculate_level_percent(&mut self) {
        if let Some(fuser) = self {
            fuser.level_percent = level_percent(fuser.level, fuser.max_level);
        }
    }
}
