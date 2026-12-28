//! The draw a lot takes as an input.
//!
//! Pattern: Value object – a published, checkable random value and the name of its source.

use crate::{Error, Result};

/// A random value that anyone can look up again, with the name of the source it comes from (for example a public
/// random beacon). The counting code never makes a random number itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Draw {
    source: String,
    bytes: Vec<u8>,
}

impl Draw {
    /// The draw `bytes` of `source`.
    ///
    /// # Errors
    /// [`Error::InvalidLot`] for an empty source name or an empty value.
    pub fn new(source: impl Into<String>, bytes: Vec<u8>) -> Result<Self> {
        let source = source.into();
        if source.trim().is_empty() {
            return Err(Error::InvalidLot("the draw has no source name".into()));
        }
        if bytes.is_empty() {
            return Err(Error::InvalidLot("the draw is empty".into()));
        }
        Ok(Self { source, bytes })
    }

    /// The name of the source.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The value, used as the seed of the lot order.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
