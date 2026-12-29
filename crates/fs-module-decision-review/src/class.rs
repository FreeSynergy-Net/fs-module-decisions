//! A review class and the table of classes.
//!
//! Pattern: Specification (a class table is built only through its check).

use crate::Refusal;

/// How a head of a class is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The checks only.
    ChecksOnly,
    /// One reader.
    OneReader,
    /// A full read.
    FullRead,
}

/// A class of review depth (the fields of the kind `review-class`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Class {
    /// The name of the class.
    pub name: String,
    /// The order of the classes: a higher number reads deeper.
    pub depth: u32,
    /// How many landable rows the class needs.
    pub landable_rows: u32,
    /// How many of them come from different advisors.
    pub different_advisors: u32,
    /// How the head is read.
    pub reading: Reading,
    /// The first row of the class can never land the head.
    pub first_row_never_landable: bool,
}

/// The classes, checked once: depth and name unique, every class needs a landable row and an advisor, never more advisors than rows.
#[derive(Clone, Debug)]
pub struct ClassTable {
    classes: Vec<Class>,
    deepest: usize,
}

impl ClassTable {
    /// The table of `classes`.
    ///
    /// # Errors
    /// The first rule a class breaks (see [`Refusal`]).
    pub fn new(classes: Vec<Class>) -> Result<Self, Refusal> {
        if classes.is_empty() {
            return Err(Refusal::NoClass);
        }
        for (n, class) in classes.iter().enumerate() {
            if class.landable_rows < 1 {
                return Err(Refusal::NoLandableRow);
            }
            if class.different_advisors < 1 {
                return Err(Refusal::NoAdvisor);
            }
            if class.different_advisors > class.landable_rows {
                return Err(Refusal::TooManyAdvisors);
            }
            for other in &classes[..n] {
                if other.depth == class.depth {
                    return Err(Refusal::DepthNotUnique);
                }
                if other.name == class.name {
                    return Err(Refusal::NameNotUnique);
                }
            }
        }
        let deepest = classes
            .iter()
            .enumerate()
            .max_by_key(|(_, c)| c.depth)
            .map_or(0, |(n, _)| n);
        Ok(Self { classes, deepest })
    }

    /// The class of this name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Class> {
        self.classes.iter().find(|c| c.name == name)
    }

    /// The deepest class: what a head gets that no rule names (fail closed).
    #[must_use]
    pub fn deepest(&self) -> &Class {
        &self.classes[self.deepest]
    }
}
