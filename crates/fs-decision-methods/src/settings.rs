//! The settings of a count and their code floors.
//!
//! Pattern: Value object with a floor – the settings arrive as an INPUT (never read from a config of the crate); a
//! setting can only be as strict as the floor or stricter, a looser value is refused.
//!
//! This type stands in for the `OperatorSettings` object until the operator trait (`fs-operator`) exists; the field
//! names are the schema of the settings of the operator `decisions.count`.

use crate::{Error, Result};

/// The lowest quorum a setting may name, in percent of the electorate: a count needs at least this share of the
/// electorate to have answered. A code floor, a setting may only tighten it.
pub const QUORUM_FLOOR_PERCENT: u8 = 1;

/// The settings of one count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Settings {
    /// Share of the electorate (1..=100) that must have answered; never below [`QUORUM_FLOOR_PERCENT`].
    pub quorum_percent: u8,
    /// Whether the draw of a lot is verified against its recorded source; a floor: it must be `true`.
    pub verify_draw: bool,
}

impl Settings {
    /// The floor itself: the loosest settings the code accepts.
    #[must_use]
    pub const fn floor() -> Self {
        Self {
            quorum_percent: QUORUM_FLOOR_PERCENT,
            verify_draw: true,
        }
    }

    /// Settings with a quorum and a draw check, judged against the floor.
    ///
    /// # Errors
    /// [`Error::FloorBroken`] for a quorum below the floor or above 100, or for `verify_draw` off.
    pub fn new(quorum_percent: u8, verify_draw: bool) -> Result<Self> {
        let settings = Self {
            quorum_percent,
            verify_draw,
        };
        settings.check()?;
        Ok(settings)
    }

    /// Judges these settings against the floor.
    ///
    /// # Errors
    /// [`Error::FloorBroken`] naming the setting.
    pub fn check(&self) -> Result<()> {
        if self.quorum_percent < QUORUM_FLOOR_PERCENT || self.quorum_percent > 100 {
            return Err(Error::FloorBroken("quorum_percent".into()));
        }
        if !self.verify_draw {
            return Err(Error::FloorBroken("verify_draw".into()));
        }
        Ok(())
    }

    /// The share of `electorate` that must have answered, rounded up, and at least one answer.
    #[must_use]
    pub fn needed(&self, electorate: u64) -> u64 {
        (electorate
            .saturating_mul(u64::from(self.quorum_percent))
            .div_ceil(100))
        .max(1)
    }
}
